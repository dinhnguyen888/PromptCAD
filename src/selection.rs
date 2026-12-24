use acadrust::{
    render::{Scene, curve_bounds},
    types::{Handle, Vector3},
};
use std::collections::HashMap;

type Point = (f64, f64);
// Accumulate by outermost INSERT so a partially enclosed block is never selected.
pub fn enclosed(s: &Scene, a: Point, b: Point) -> Vec<Handle> {
    let mut hits = HashMap::new();
    let mut visit = |id: Handle, p: Vector3| {
        let inside = (a.0.min(b.0)..=a.0.max(b.0)).contains(&p.x)
            && (a.1.min(b.1)..=a.1.max(b.1)).contains(&p.y);
        *hits.entry(id).or_insert(true) &= inside;
    };
    for stroke in &s.strokes {
        let id = stroke.source.selection_handle();
        for &p in &stroke.points {
            visit(id, p)
        }
        for c in &stroke.curves {
            let (lo, hi) = curve_bounds(c);
            visit(id, lo);
            visit(id, hi);
        }
    }
    for f in &s.fills {
        for &p in &f.triangles {
            visit(f.source.selection_handle(), p)
        }
    }
    for f in &s.pictures {
        for &p in &f.triangles {
            visit(f.source.selection_handle(), p)
        }
    }
    for g in &s.glyphs {
        let x = g.axis_x
            * (g.height * g.width_factor.abs() * g.text.chars().count().max(1) as f64 * 0.6);
        let y = g.axis_y * g.height;
        for p in [g.anchor, g.anchor + x, g.anchor + y, g.anchor + x + y] {
            visit(g.source.selection_handle(), p)
        }
    }
    hits.into_iter()
        .filter_map(|(id, ok)| ok.then_some(id))
        .collect()
}

#[test]
fn plate_selection() {
    let path = std::path::Path::new("samples/plate.dxf");
    let mut doc = super::read(path).unwrap();
    assert_eq!(doc.entities().count(), 14);
    let s = super::scene(&doc, path);
    assert_eq!(enclosed(&s, (121., 71.), (-1., -1.)).len(), 14);
    assert_eq!(enclosed(&s, (5., 5.), (15., 15.)).len(), 1);
    assert!(enclosed(&s, (8., 8.), (15., 15.)).is_empty());
    doc.layers.get_mut("HOLES").unwrap().flags.off = true;
    let hidden = super::scene(&doc, path);
    assert_eq!(enclosed(&hidden, (-1., -1.), (121., 71.)).len(), 8);
}
