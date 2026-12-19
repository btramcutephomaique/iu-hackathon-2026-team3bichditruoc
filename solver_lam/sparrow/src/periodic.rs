//! Periodic (cylindrical) strip, opt-in via env SPARROW_PERIODIC=<ext>.
//! The container keeps its width W; the period (tiling stride) is S = container_bbox.x_max - ext.
//! Every collision query of an item is repeated with the item shifted by +S and -S
//! (ignoring the container exterior), so a piece crossing x = S must clear the pieces near x = 0
//! of the next copy. Added for the IT Hackathon 2026 nesting experiments (E18+).
use jagua_rs::collision_detection::hazards::filter::HazardFilter;
use jagua_rs::collision_detection::hazards::{BasicHazardEntity, HazKey};
use jagua_rs::entities::Layout;
use std::sync::OnceLock;

static EXT: OnceLock<Option<f32>> = OnceLock::new();

pub fn ext() -> Option<f32> {
    *EXT.get_or_init(|| std::env::var("SPARROW_PERIODIC").ok().and_then(|s| s.parse::<f32>().ok()))
}

/// Tiling stride, if periodic mode is on.
pub fn stride(l: &Layout) -> Option<f32> {
    ext().map(|e| l.container().outer_cd().bbox().x_max - e)
}

/// Ignores the container exterior (the shifted copy lies outside the container by construction).
pub struct NoExterior;

impl HazardFilter<BasicHazardEntity> for NoExterior {
    fn is_irrelevant(&self, _: HazKey, e: &BasicHazardEntity) -> bool {
        matches!(e, BasicHazardEntity::Exterior)
    }
}
