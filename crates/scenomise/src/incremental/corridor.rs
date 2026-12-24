use std::collections::BTreeSet;

use sceno::{Hold, InstanceId, Rect, Scene, Size2, StandIn, Vec2};
use scenograph::{CorridorAxes, IncrementalPlacementSettings};

use crate::relax::{inflate_rect, item_clearance, placed_bounds, separating_shift};

pub(super) fn fold_origin(scene: &Scene, fold: &sceno::Fold) -> (Vec2, f32, Option<usize>) {
    match fold.stand_in {
        StandIn::Member(member) => {
            let idx = member.0 as usize;
            let pos = scene.items[idx].transform.translate;
            let clear = item_clearance(&scene.items[idx].footprint).max(8.0);
            (pos, clear, Some(idx))
        },
        StandIn::Summary { .. } => {
            let mut sum = Vec2::ZERO;
            for &m in &fold.members {
                let p = scene.items[m.0 as usize].transform.translate;
                sum.x += p.x;
                sum.y += p.y;
            }
            let denom = (fold.members.len().max(1)) as f32;
            (Vec2::new(sum.x / denom, sum.y / denom), 0.0, None)
        },
    }
}

pub(super) fn pack_member_cluster(
    scene: &Scene,
    members: &[InstanceId],
    gap: f32,
) -> (Vec<Vec2>, Size2) {
    let n = members.len().max(1);
    let cols = (crate::math::sqrt(n as f32).ceil() as usize).max(1);
    let rows = n.div_ceil(cols);
    let (mut max_w, mut max_h) = (16.0_f32, 16.0_f32);
    for id in members {
        if let Some(b) = scene.items[id.0 as usize].footprint.bounds() {
            max_w = max_w.max(b.size.w);
            max_h = max_h.max(b.size.h);
        }
    }
    let cell_w = max_w + gap;
    let cell_h = max_h + gap;
    let total_w = cols as f32 * cell_w;
    let total_h = rows as f32 * cell_h;
    let start_x = -total_w * 0.5 + cell_w * 0.5;
    let start_y = -total_h * 0.5 + cell_h * 0.5;
    let slots = (0..members.len())
        .map(|i| {
            let col = (i % cols) as f32;
            let row = (i / cols) as f32;
            Vec2::new(start_x + col * cell_w, start_y + row * cell_h)
        })
        .collect();
    (slots, Size2::new(total_w, total_h))
}

pub(super) fn corridor_unit_vectors(axes: CorridorAxes) -> Vec<Vec2> {
    let d = core::f32::consts::FRAC_1_SQRT_2;
    match axes {
        CorridorAxes::Cardinal4 => vec![
            Vec2::new(1.0, 0.0),
            Vec2::new(0.0, 1.0),
            Vec2::new(-1.0, 0.0),
            Vec2::new(0.0, -1.0),
        ],
        CorridorAxes::Octant8 => vec![
            Vec2::new(1.0, 0.0),
            Vec2::new(d, d),
            Vec2::new(0.0, 1.0),
            Vec2::new(-d, d),
            Vec2::new(-1.0, 0.0),
            Vec2::new(-d, -d),
            Vec2::new(0.0, -1.0),
            Vec2::new(d, -d),
        ],
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn evaluate_corridor(
    scene: &Scene,
    box_center: Vec2,
    box_size: Size2,
    dir: Vec2,
    stand_in_idx: Option<usize>,
    hidden_set: &BTreeSet<usize>,
    fold_effect: &sceno::FoldEffect,
    role: &[Hold],
    held: &[bool],
    placement: &IncrementalPlacementSettings,
) -> Option<(f32, Vec<(usize, Vec2)>)> {
    let box_rect = inflate_rect(
        Rect::new(
            Vec2::new(
                box_center.x - box_size.w * 0.5,
                box_center.y - box_size.h * 0.5,
            ),
            box_size,
        ),
        placement.item_gap * 0.5,
    );
    for backdrop in scene.backdrops.iter().filter(|b| b.collidable) {
        if let Some(obs) = placed_bounds(&backdrop.footprint, backdrop.transform)
            && separating_shift(box_rect, obs).is_some()
        {
            return None;
        }
    }

    let perp = Vec2::new(-dir.y, dir.x);
    let tube_half_width =
        0.5 * (perp.x.abs() * box_size.w + perp.y.abs() * box_size.h) + placement.item_gap * 0.5;
    let box_half_along =
        0.5 * (dir.x.abs() * box_size.w + dir.y.abs() * box_size.h) + placement.item_gap * 0.5;

    let mut candidates: Vec<(f32, f32, usize)> = Vec::new();
    for (j, item) in scene.items.iter().enumerate() {
        if Some(j) == stand_in_idx
            || hidden_set.contains(&j)
            || !fold_effect.is_shown(InstanceId(j as u32), item.visible)
        {
            continue;
        }
        let rel = Vec2::new(
            item.transform.translate.x - box_center.x,
            item.transform.translate.y - box_center.y,
        );
        let along = rel.x * dir.x + rel.y * dir.y;
        let across = (rel.x * perp.x + rel.y * perp.y).abs();
        let extent = item
            .footprint
            .bounds()
            .map_or(8.0, |b| 0.5 * (dir.x.abs() * b.size.w + dir.y.abs() * b.size.h));
        let across_ext = item
            .footprint
            .bounds()
            .map_or(8.0, |b| 0.5 * (perp.x.abs() * b.size.w + perp.y.abs() * b.size.h));
        if across <= tube_half_width + across_ext && along + extent > -box_half_along {
            candidates.push((along, extent, j));
        }
    }
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.2.cmp(&b.2)));

    let mut front = box_half_along;
    let mut cost = 0.0_f32;
    let mut shifts = Vec::new();
    for (along, extent, idx) in candidates {
        let min_center = front + extent;
        if along >= min_center {
            break;
        }
        if held[idx] {
            return None;
        }
        let push = min_center - along;
        if role[idx] == Hold::Anchored {
            cost += push * (2.0 + placement.penalty.prior_tether * 2.0);
        } else {
            cost += push * (1.0 + placement.penalty.prior_tether * 0.25);
            shifts.push((idx, Vec2::new(dir.x * push, dir.y * push)));
        }
        front = min_center + extent + placement.item_gap;
    }
    Some((cost, shifts))
}
