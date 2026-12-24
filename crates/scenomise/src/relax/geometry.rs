use std::collections::BTreeSet;

use sceno::{Footprint, Rect, Scene, Size2, Transform2, Vec2};

pub(crate) fn item_clearance(footprint: &Footprint) -> f32 {
    footprint
        .bounds()
        .map(|b| b.size.w.max(b.size.h) * 0.5)
        .unwrap_or(0.0)
}

pub(crate) fn placed_bounds(footprint: &Footprint, transform: Transform2) -> Option<Rect> {
    let local = footprint.bounds()?;
    let min = local.origin;
    let max = Vec2::new(local.origin.x + local.size.w, local.origin.y + local.size.h);
    let corners = [
        transform.apply(min),
        transform.apply(Vec2::new(max.x, min.y)),
        transform.apply(max),
        transform.apply(Vec2::new(min.x, max.y)),
    ];
    let (mut min_x, mut min_y, mut max_x, mut max_y) =
        (corners[0].x, corners[0].y, corners[0].x, corners[0].y);
    for corner in &corners[1..] {
        min_x = min_x.min(corner.x);
        min_y = min_y.min(corner.y);
        max_x = max_x.max(corner.x);
        max_y = max_y.max(corner.y);
    }
    Some(Rect::new(
        Vec2::new(min_x, min_y),
        Size2::new(max_x - min_x, max_y - min_y),
    ))
}

pub(crate) fn separating_shift(item: Rect, obstacle: Rect) -> Option<Vec2> {
    let item_max = Vec2::new(item.origin.x + item.size.w, item.origin.y + item.size.h);
    let obstacle_max = Vec2::new(
        obstacle.origin.x + obstacle.size.w,
        obstacle.origin.y + obstacle.size.h,
    );
    if item_max.x <= obstacle.origin.x
        || obstacle_max.x <= item.origin.x
        || item_max.y <= obstacle.origin.y
        || obstacle_max.y <= item.origin.y
    {
        return None;
    }
    let candidates = [
        Vec2::new(obstacle.origin.x - item_max.x, 0.0),
        Vec2::new(obstacle_max.x - item.origin.x, 0.0),
        Vec2::new(0.0, obstacle.origin.y - item_max.y),
        Vec2::new(0.0, obstacle_max.y - item.origin.y),
    ];
    candidates.into_iter().min_by(|left, right| {
        let left_len = left.x.abs() + left.y.abs();
        let right_len = right.x.abs() + right.y.abs();
        left_len.total_cmp(&right_len)
    })
}

pub(crate) fn linked_pairs(scene: &Scene) -> BTreeSet<(u32, u32)> {
    let mut set = BTreeSet::new();
    for rel in &scene.relations {
        let (u, v) = (rel.from.0, rel.to.0);
        if u != v {
            set.insert(if u < v { (u, v) } else { (v, u) });
        }
    }
    set
}

pub(crate) fn inflate_rect(rect: Rect, pad: f32) -> Rect {
    Rect::new(
        Vec2::new(rect.origin.x - pad, rect.origin.y - pad),
        Size2::new(
            (rect.size.w + pad * 2.0).max(0.0),
            (rect.size.h + pad * 2.0).max(0.0),
        ),
    )
}

pub(crate) fn refresh_bounds_and_relations(scene: &mut Scene) {
    if let Some(first) = scene.items.first() {
        let mut bounds = Rect::new(first.transform.translate, Size2::new(0.0, 0.0));
        for item in &scene.items {
            bounds = bounds.union(Rect::new(item.transform.translate, Size2::new(0.0, 0.0)));
        }
        scene.bounds = bounds;
    }
    crate::relation_forms::refresh_scene(scene);
}

pub(crate) fn resolve_residual_overlaps(
    scene: &mut Scene,
    active: &[bool],
    locked: &mut [bool],
    immovable: &[bool],
    is_fresh: &[bool],
) {
    let linked = linked_pairs(scene);
    let mut rects: Vec<Option<Rect>> = scene
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            active[i]
                .then(|| placed_bounds(&item.footprint, item.transform))
                .flatten()
                .map(|r| inflate_rect(r, 1.0))
        })
        .collect();

    for pass in 0..80 {
        let mut moved = false;
        for a in 0..rects.len() {
            if rects[a].is_none() {
                continue;
            }
            for b in (a + 1)..rects.len() {
                if locked[a] && locked[b] {
                    continue;
                }
                let (Some(ra), Some(rb)) = (rects[a], rects[b]) else {
                    continue;
                };
                if ra.origin.x + ra.size.w <= rb.origin.x
                    || rb.origin.x + rb.size.w <= ra.origin.x
                    || ra.origin.y + ra.size.h <= rb.origin.y
                    || rb.origin.y + rb.size.h <= ra.origin.y
                    || linked.contains(&(a as u32, b as u32))
                {
                    continue;
                }
                let Some(mut shift) = separating_shift(ra, rb) else {
                    continue;
                };
                if shift == Vec2::ZERO {
                    shift = Vec2::new(2.0, 0.0);
                }
                if pass >= 24 {
                    if locked[a] && !immovable[a] {
                        locked[a] = false;
                    }
                    if locked[b] && !immovable[b] {
                        locked[b] = false;
                    }
                }
                moved = true;
                let (da, db) = match (locked[a], locked[b]) {
                    (true, false) => (Vec2::ZERO, Vec2::new(-shift.x, -shift.y)),
                    (false, true) => (shift, Vec2::ZERO),
                    (false, false) => {
                        let wa = match (is_fresh[a], is_fresh[b]) {
                            (true, false) => 0.85,
                            (false, true) => 0.15,
                            _ => 0.5,
                        };
                        let wb = 1.0 - wa;
                        (
                            Vec2::new(shift.x * wa, shift.y * wa),
                            Vec2::new(-shift.x * wb, -shift.y * wb),
                        )
                    },
                    (true, true) => (Vec2::ZERO, Vec2::ZERO),
                };
                apply_rect_delta(scene, &mut rects, a, da);
                apply_rect_delta(scene, &mut rects, b, db);
            }
        }
        if !moved {
            break;
        }
    }
}

fn apply_rect_delta(scene: &mut Scene, rects: &mut [Option<Rect>], idx: usize, delta: Vec2) {
    if delta == Vec2::ZERO {
        return;
    }
    scene.items[idx].transform.translate.x += delta.x;
    scene.items[idx].transform.translate.y += delta.y;
    if let Some(rect) = &mut rects[idx] {
        rect.origin.x += delta.x;
        rect.origin.y += delta.y;
    }
}
