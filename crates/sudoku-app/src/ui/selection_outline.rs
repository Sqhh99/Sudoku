//! The selection is drawn as one connected shape: the boundary of the
//! selected cells, with rounded corners, filled with a tint and outlined.

use crate::ui::board::Geometry;
use gpui::{Bounds, Hsla, PathBuilder, Pixels, Point, Window, point, px};
use std::collections::HashMap;
use sudoku_core::{CellSet, cell_at, col_of, row_of};

/// A corner of the cell lattice: `(x, y)` with `0..=9` on each axis.
type LatticePoint = (i8, i8);

/// Traces the boundary of the selected cells. Returns closed loops of
/// corner points, clockwise on screen around selected areas (holes run the
/// other way, so a non-zero fill leaves them empty).
pub fn outline_loops(selection: CellSet) -> Vec<Vec<LatticePoint>> {
    let selected =
        |r: i8, c: i8| (0..9).contains(&r) && (0..9).contains(&c) && selection.contains(cell_at(r as u8, c as u8));
    // Directed boundary edges, going clockwise around each selected cell.
    let mut edges: HashMap<LatticePoint, Vec<LatticePoint>> = HashMap::new();
    let mut add = |from: LatticePoint, to: LatticePoint| edges.entry(from).or_default().push(to);
    for cell in selection.iter() {
        let (r, c) = (row_of(cell) as i8, col_of(cell) as i8);
        if !selected(r - 1, c) {
            add((c, r), (c + 1, r));
        }
        if !selected(r, c + 1) {
            add((c + 1, r), (c + 1, r + 1));
        }
        if !selected(r + 1, c) {
            add((c + 1, r + 1), (c, r + 1));
        }
        if !selected(r, c - 1) {
            add((c, r + 1), (c, r));
        }
    }

    let mut loops = Vec::new();
    while let Some(&start) = edges.iter().find(|(_, v)| !v.is_empty()).map(|(k, _)| k) {
        let mut points = vec![start];
        let mut current = start;
        let mut direction: Option<(i8, i8)> = None;
        while let Some(outgoing) = edges.get_mut(&current).filter(|o| !o.is_empty()) {
            // Where two areas touch only at a corner, keep them apart by
            // preferring a right turn, then straight on, then a left turn.
            let pick = match direction {
                Some((dx, dy)) => {
                    let preference = [(-dy, dx), (dx, dy), (dy, -dx)];
                    preference
                        .iter()
                        .find_map(|want| {
                            outgoing
                                .iter()
                                .position(|&(x, y)| (x - current.0, y - current.1) == *want)
                        })
                        .unwrap_or(0)
                }
                None => 0,
            };
            let next = outgoing.swap_remove(pick);
            direction = Some((next.0 - current.0, next.1 - current.1));
            current = next;
            if current == start {
                break;
            }
            points.push(current);
        }
        loops.push(simplify(points));
    }
    loops
}

/// Drops points where the outline continues straight on.
fn simplify(points: Vec<LatticePoint>) -> Vec<LatticePoint> {
    let n = points.len();
    (0..n)
        .filter(|&i| {
            let (p, v, q) = (points[(i + n - 1) % n], points[i], points[(i + 1) % n]);
            (v.0 - p.0, v.1 - p.1) != (q.0 - v.0, q.1 - v.1)
        })
        .map(|i| points[i])
        .collect()
}

/// Pixel position of a lattice line: the middle of the grid line between
/// two cells, or just inside the frame at the board's edge.
fn lattice_to_px(g: Geometry, i: i8, edge_inset: f32) -> f32 {
    match i {
        0 => g.offset(0) + edge_inset,
        9 => g.offset(8) + g.cell - edge_inset,
        _ => (g.offset(i as u8 - 1) + g.cell + g.offset(i as u8)) / 2.0,
    }
}

type Pt = (f32, f32);

/// Adds a rounded-corner polygon to `builder`.
fn add_rounded_loop(builder: &mut PathBuilder, corners: &[(f32, f32)], radius: f32, origin: Point<Pixels>) {
    let n = corners.len();
    if n < 3 {
        return;
    }
    let at = |(x, y): (f32, f32)| point(origin.x + px(x), origin.y + px(y));
    let unit = |a: (f32, f32), b: (f32, f32)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt().max(0.001);
        ((dx / len, dy / len), len)
    };
    // Each corner is replaced by a quadratic curve from `a` to `b`.
    // (curve start, corner, curve end) for every corner.
    let rounded: Vec<(Pt, Pt, Pt)> = (0..n)
        .map(|i| {
            let (p, v, q) = (corners[(i + n - 1) % n], corners[i], corners[(i + 1) % n]);
            let ((ix, iy), in_len) = unit(p, v);
            let ((ox, oy), out_len) = unit(v, q);
            let r = radius.min(in_len / 2.0).min(out_len / 2.0);
            ((v.0 - ix * r, v.1 - iy * r), v, (v.0 + ox * r, v.1 + oy * r))
        })
        .collect();
    builder.move_to(at(rounded[0].2));
    for k in 1..=n {
        let (a, v, b) = rounded[k % n];
        builder.line_to(at(a));
        builder.curve_to(at(b), at(v));
    }
    builder.close();
}

/// Paints the selection: tinted fill plus a coloured outline.
pub fn paint_selection(
    bounds: Bounds<Pixels>,
    g: Geometry,
    loops: &[Vec<LatticePoint>],
    fill: Hsla,
    stroke: Hsla,
    window: &mut Window,
) {
    let width = 2.5;
    let radius = g.cell * 0.14;
    let corners: Vec<Vec<(f32, f32)>> = loops
        .iter()
        .map(|l| {
            l.iter()
                .map(|&(x, y)| (lattice_to_px(g, x, width / 2.0), lattice_to_px(g, y, width / 2.0)))
                .collect()
        })
        .collect();
    let mut fill_path = PathBuilder::fill();
    let mut stroke_path = PathBuilder::stroke(px(width));
    for c in &corners {
        add_rounded_loop(&mut fill_path, c, radius, bounds.origin);
        add_rounded_loop(&mut stroke_path, c, radius, bounds.origin);
    }
    if let Ok(path) = fill_path.build() {
        window.paint_path(path, fill);
    }
    if let Ok(path) = stroke_path.build() {
        window.paint_path(path, stroke);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(cells: &[(u8, u8)]) -> CellSet {
        cells.iter().map(|&(r, c)| cell_at(r, c)).collect()
    }

    #[test]
    fn single_cell_is_a_square() {
        let loops = outline_loops(set(&[(4, 4)]));
        assert_eq!(loops.len(), 1);
        assert_eq!(loops[0].len(), 4);
    }

    #[test]
    fn adjacent_cells_merge_into_one_shape() {
        // The S-shape from the reference image: 4 cells, 8 corners.
        let loops = outline_loops(set(&[(3, 5), (4, 4), (4, 5), (5, 4)]));
        assert_eq!(loops.len(), 1);
        assert_eq!(loops[0].len(), 8);
    }

    #[test]
    fn diagonal_cells_stay_separate() {
        let loops = outline_loops(set(&[(0, 0), (1, 1)]));
        assert_eq!(loops.len(), 2);
        assert!(loops.iter().all(|l| l.len() == 4));
    }

    #[test]
    fn ring_has_an_inner_loop() {
        let mut cells = Vec::new();
        for r in 2..5 {
            for c in 2..5 {
                if (r, c) != (3, 3) {
                    cells.push((r, c));
                }
            }
        }
        let loops = outline_loops(set(&cells));
        assert_eq!(loops.len(), 2);
    }
}
