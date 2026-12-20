//! SVG visualiser: one colour per piece type, set_id as label.
use crate::model::*;
use std::fmt::Write;

pub fn render(inst: &Instance, sol: &Solution, title: &str) -> String {
    let s = 0.25; // px per mm
    let (w, h) = (inst.l * s, inst.w * s);
    let mut o = String::new();
    writeln!(o, r#"<svg xmlns="http://www.w3.org/2000/svg" width="{:.0}" height="{:.0}" viewBox="-10 -30 {:.0} {:.0}">"#, w + 20.0, h + 40.0, w + 20.0, h + 40.0).unwrap();
    writeln!(o, r#"<text x="0" y="-10" font-size="14" font-family="monospace">{title}</text>"#).unwrap();
    // y axis up: flip so (0,0) is bottom-left
    writeln!(o, r#"<g transform="translate(0,{h:.2}) scale({s},-{s})">"#).unwrap();
    writeln!(o, r##"<rect x="0" y="0" width="{}" height="{}" fill="#f7f7f2" stroke="#333" stroke-width="4"/>"##, inst.l, inst.w).unwrap();
    for p in &sol.placements {
        let t = inst.type_index(&p.piece_id).unwrap_or(0);
        let fill = color(t);
        if let Some(v) = &p.vertices {
            let pts: Vec<String> = v.iter().map(|q| format!("{:.2},{:.2}", q[0], q[1])).collect();
            writeln!(o, r##"<polygon points="{}" fill="{fill}" stroke="#222" stroke-width="1"/>"##, pts.join(" ")).unwrap();
        }
        if let (Some(c), Shape::Circle(r)) = (p.center, &inst.types[t].shape) {
            writeln!(o, r##"<circle cx="{:.2}" cy="{:.2}" r="{r}" fill="{fill}" stroke="#222" stroke-width="1"/>"##, c[0], c[1]).unwrap();
        }
    }
    o.push_str("</g></svg>\n");
    o
}

/// distinct pastel colour per type, as hex (works in every SVG viewer)
fn color(t: usize) -> String {
    let hue = ((t * 137) % 360) as f64;
    let (s, l) = (0.55, 0.65);
    let c = (1.0 - (2.0 * l - 1.0_f64).abs()) * s;
    let hp = hue / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    let f = |v: f64| ((v + m) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", f(r), f(g), f(b))
}
