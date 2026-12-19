use crate::eval::collision_loss::CollisionLossEvaluator;
use crate::eval::sample_eval::{SampleEval, SampleEvaluator};
use crate::quantify::tracker::CollisionTracker;
use jagua_rs::collision_detection::hazards::collector::BasicHazardCollector;
use jagua_rs::collision_detection::hazards::filter::NoFilter;
use jagua_rs::collision_detection::hazards::{BasicHazardEntity, HazKey};
use jagua_rs::entities::{Item, Layout, PItemKey};
use jagua_rs::geometry::geo_traits::TransformableFrom;
use jagua_rs::geometry::primitives::SPolygon;
use jagua_rs::geometry::DTransformation;

pub struct SeparationEvaluator<'a> {
    layout: &'a Layout,
    item: &'a Item,
    collector: BasicHazardCollector,
    current_hazard: (HazKey, BasicHazardEntity),
    loss_evaluator: CollisionLossEvaluator<'a>,
    shape_buff: SPolygon,
    ghost_buff: SPolygon,
    ghost_collector: BasicHazardCollector,
    n_evals: usize,
}

impl<'a> SeparationEvaluator<'a> {
    pub fn new(
        layout: &'a Layout,
        item: &'a Item,
        current_pk: PItemKey,
        ct: &'a CollisionTracker,
    ) -> Self {
        let current_entity = BasicHazardEntity::from((current_pk, &layout.placed_items()[current_pk]));
        let current_haz_key = layout
            .cde()
            .haz_key(&current_entity)
            .expect("placed item should be registered in the CDE");
        let current_hazard = (current_haz_key, current_entity);

        Self {
            layout,
            item,
            collector: BasicHazardCollector::with_capacity(layout.placed_items().len() + 1),
            current_hazard,
            loss_evaluator: CollisionLossEvaluator::new(layout, ct, current_pk),
            shape_buff: item.shape_cd().as_ref().clone(),
            ghost_buff: item.shape_cd().as_ref().clone(),
            ghost_collector: BasicHazardCollector::with_capacity(layout.placed_items().len() + 1),
            n_evals: 0,
        }
    }
}

impl<'a> SampleEvaluator for SeparationEvaluator<'a> {
    /// Evaluates a transformation. An upper bound can be provided to early terminate the process.
    /// Algorithm 7 from https://doi.org/10.48550/arXiv.2509.13329
    fn evaluate_sample(&mut self, dt: DTransformation, upper_bound: Option<SampleEval>) -> SampleEval {
        self.n_evals += 1;
        let cde = self.layout.cde();

        // Calculate an upper bound of quantification, above which samples are guaranteed to be rejected (because they are dominated by previous ones).
        let loss_bound = match upper_bound {
            Some(SampleEval::Collision { loss }) => loss,
            Some(SampleEval::Clear { .. }) => 0.0,
            _ => f32::INFINITY,
        };
        let shape = self
            .shape_buff
            .transform_from(self.item.shape_cd().as_ref(), &dt.compose());
        self.collector.clear();
        // Mark the moving item's existing hazard as already collected so traversal skips it.
        self.collector.insert(self.current_hazard.0, self.current_hazard.1);
        let n_ignored_hazards = self.collector.len();
        self.loss_evaluator.reload(loss_bound, shape);

        let mut should_stop = |hazard| self.loss_evaluator.add(hazard, shape);
        let stopped_during_surrogate_check = cde.collect_surrogate_collisions_until(
            shape,
            &NoFilter,
            &mut self.collector,
            &mut should_stop,
        );

        if stopped_during_surrogate_check {
            return SampleEval::Invalid;
        }
        let stopped_during_precise_check = cde.collect_poly_collisions_until(
            shape,
            &NoFilter,
            &mut self.collector,
            &mut should_stop,
        );
        if stopped_during_precise_check {
            return SampleEval::Invalid;
        }
        let mut ghost_hit = false;
        if let Some(s) = crate::periodic::stride(self.layout) {
            if shape.bbox().width() > s {
                // the item would overlap its own copy in the next period
                let t = dt.compose().translate((s, 0.0));
                let gshape = self.ghost_buff.transform_from(self.item.shape_cd().as_ref(), &t);
                ghost_hit = true;
                if self.loss_evaluator.add_self(shape, gshape) {
                    return SampleEval::Invalid;
                }
            }
            for sh in [s, -s] {
                let t = dt.compose().translate((sh, 0.0));
                let gshape = self.ghost_buff.transform_from(self.item.shape_cd().as_ref(), &t);
                self.ghost_collector.clear();
                self.ghost_collector.insert(self.current_hazard.0, self.current_hazard.1);
                let le = &mut self.loss_evaluator;
                let mut stop = |hazard| le.add(hazard, gshape);
                if cde.collect_surrogate_collisions_until(gshape, &crate::periodic::NoExterior, &mut self.ghost_collector, &mut stop) {
                    return SampleEval::Invalid;
                }
                if cde.collect_poly_collisions_until(gshape, &crate::periodic::NoExterior, &mut self.ghost_collector, &mut stop) {
                    return SampleEval::Invalid;
                }
                if self.ghost_collector.len() > 1 {
                    ghost_hit = true;
                }
            }
        }
        if self.collector.len() == n_ignored_hazards && !ghost_hit {
            SampleEval::Clear { loss: 0.0 }
        } else {
            SampleEval::Collision { loss: self.loss_evaluator.loss() }
        }
    }

    fn n_evals(&self) -> usize {
        self.n_evals
    }
}
