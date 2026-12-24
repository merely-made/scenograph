use std::collections::{BTreeMap, BTreeSet};

use sceno::{FoldError, Hold, InstanceId, Rect, Scene, Size2, Vec2};
use scenograph::IncrementalPlacementSettings;

use crate::relax::{
    Relaxation, item_clearance, linked_pairs, placed_bounds, refresh_bounds_and_relations,
    relax_incremental, relax_incremental_with_unlocked, resolve_roles_and_holds, separating_shift,
};

#[path = "incremental/corridor.rs"]
mod corridor;

#[derive(Debug, Clone, PartialEq)]
pub struct IncrementalReport {
    pub existing_count: usize,
    pub displaced_over_1px: usize,
    pub displaced_fraction: f32,
    pub max_displacement: f32,
    pub mean_displacement: f32,
    pub chosen_direction: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnfoldError {
    FoldOutOfBounds { index: usize, count: usize },
    InvalidFold(FoldError),
}

impl std::fmt::Display for UnfoldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FoldOutOfBounds { index, count } => {
                write!(f, "fold index {index} is out of bounds for {count} active folds")
            },
            Self::InvalidFold(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for UnfoldError {}

pub fn place_neighbors(
    scene: &mut Scene,
    anchor: InstanceId,
    neighbors: &[InstanceId],
    roles: &[(InstanceId, Hold)],
    placement: &IncrementalPlacementSettings,
    relaxation: &Relaxation,
) -> IncrementalReport {
    let placement = placement.sanitized();
    let count = scene.items.len();
    let anchor_idx = anchor.0 as usize;
    let valid_neighbors: Vec<InstanceId> = neighbors
        .iter()
        .copied()
        .filter(|id| (id.0 as usize) < count && *id != anchor)
        .collect();
    if anchor_idx >= count || valid_neighbors.is_empty() {
        return empty_report();
    }

    let fold_effect = scene.fold_effect();
    let neighbor_set: BTreeSet<usize> = valid_neighbors.iter().map(|id| id.0 as usize).collect();
    let (role, held) = resolve_roles_and_holds(scene, relaxation.role, roles);
    let before = snapshot_existing(scene, &fold_effect, &neighbor_set, &held);

    let anchor_pos = scene.items[anchor_idx].transform.translate;
    let anchor_clear = item_clearance(&scene.items[anchor_idx].footprint).max(8.0);
    let child_clear = valid_neighbors
        .iter()
        .map(|id| item_clearance(&scene.items[id.0 as usize].footprint))
        .fold(8.0_f32, f32::max);
    let base_radius = anchor_clear + child_clear + placement.item_gap;
    let sectors = usize::from(placement.candidate_sectors);

    let costs = score_sectors(
        scene,
        anchor_idx,
        base_radius,
        child_clear,
        &neighbor_set,
        &role,
        &held,
        &fold_effect,
        &placement,
    );
    let best_start = best_sector_arc(&costs, valid_neighbors.len().min(sectors));

    seed_neighbors_in_arc(
        scene,
        anchor_pos,
        base_radius,
        child_clear + placement.item_gap * 0.5,
        sectors,
        best_start,
        &valid_neighbors,
    );

    refresh_bounds_and_relations(scene);
    relax_incremental(
        scene,
        relaxation,
        &placement.penalty,
        roles,
        &valid_neighbors,
    );
    measure_report(scene, &before, best_start)
}

/// Expands `scene.folds[fold_index]` in place by clearing the lowest-cost directional corridor
/// around its stand-in or summary centroid and relaxing locally.
///
/// # Errors
///
/// Returns [`UnfoldError`] if `fold_index` is out of bounds or if the target fold fails
/// [`sceno::Fold::validate`].
pub fn unfold_corridor(
    scene: &mut Scene,
    fold_index: usize,
    roles: &[(InstanceId, Hold)],
    placement: &IncrementalPlacementSettings,
    relaxation: &Relaxation,
) -> Result<IncrementalReport, UnfoldError> {
    if fold_index >= scene.folds.len() {
        return Err(UnfoldError::FoldOutOfBounds {
            index: fold_index,
            count: scene.folds.len(),
        });
    }
    let item_count = scene.items.len();
    scene.folds[fold_index]
        .validate(|id| (id.0 as usize) < item_count)
        .map_err(UnfoldError::InvalidFold)?;

    let placement = placement.sanitized();
    let pre_fold_effect = scene.fold_effect();
    let (role, held) = resolve_roles_and_holds(scene, relaxation.role, roles);
    let fold = scene.folds.remove(fold_index);
    let hidden: Vec<InstanceId> = fold.hidden().collect();
    let hidden_set: BTreeSet<usize> = hidden.iter().map(|id| id.0 as usize).collect();
    let before = snapshot_existing(scene, &pre_fold_effect, &hidden_set, &held);

    let (origin, stand_in_clear, stand_in_idx) = corridor::fold_origin(scene, &fold);
    let post_fold_effect = scene.fold_effect();
    let (local_slots, box_size) =
        corridor::pack_member_cluster(scene, &hidden, placement.item_gap);
    let axes = corridor::corridor_unit_vectors(placement.corridor_axes);

    let mut best_axis = 0usize;
    let mut best_cost = f32::INFINITY;
    let mut best_shifts: Vec<(usize, Vec2)> = Vec::new();
    let mut best_center = origin;

    for (axis_idx, dir) in axes.iter().copied().enumerate() {
        let box_half_along = 0.5 * (dir.x.abs() * box_size.w + dir.y.abs() * box_size.h);
        let offset = if stand_in_idx.is_some() {
            stand_in_clear + box_half_along + placement.item_gap
        } else {
            0.0
        };
        let center = Vec2::new(origin.x + dir.x * offset, origin.y + dir.y * offset);
        if let Some((cost, shifts)) = corridor::evaluate_corridor(
            scene,
            center,
            box_size,
            dir,
            stand_in_idx,
            &hidden_set,
            &post_fold_effect,
            &role,
            &held,
            &placement,
        ) && cost < best_cost
        {
            best_cost = cost;
            best_axis = axis_idx;
            best_shifts = shifts;
            best_center = center;
        }
    }

    let shifted_ids: Vec<InstanceId> = best_shifts
        .iter()
        .map(|&(idx, _)| InstanceId(idx as u32))
        .collect();
    for (idx, delta) in best_shifts {
        scene.items[idx].transform.translate.x += delta.x;
        scene.items[idx].transform.translate.y += delta.y;
    }
    for (member, slot) in hidden.iter().zip(local_slots.iter()) {
        let idx = member.0 as usize;
        if !held[idx] {
            scene.items[idx].transform.translate =
                Vec2::new(best_center.x + slot.x, best_center.y + slot.y);
        }
    }

    refresh_bounds_and_relations(scene);
    relax_incremental_with_unlocked(
        scene,
        relaxation,
        &placement.penalty,
        roles,
        &hidden,
        &shifted_ids,
    );
    Ok(measure_report(scene, &before, best_axis))
}

pub fn count_non_linked_overlaps(scene: &Scene) -> usize {
    let effect = scene.fold_effect();
    let linked = linked_pairs(scene);
    let bounds: Vec<Option<Rect>> = scene
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            effect
                .is_shown(InstanceId(i as u32), item.visible)
                .then(|| placed_bounds(&item.footprint, item.transform))
                .flatten()
        })
        .collect();
    let mut overlaps = 0;
    for (a, maybe_ba) in bounds.iter().enumerate() {
        let Some(ba) = *maybe_ba else {
            continue;
        };
        for (b, maybe_bb) in bounds.iter().enumerate().skip(a + 1) {
            let Some(bb) = *maybe_bb else {
                continue;
            };
            if ba.origin.x + ba.size.w <= bb.origin.x
                || bb.origin.x + bb.size.w <= ba.origin.x
                || ba.origin.y + ba.size.h <= bb.origin.y
                || bb.origin.y + bb.size.h <= ba.origin.y
                || linked.contains(&(a as u32, b as u32))
            {
                continue;
            }
            if separating_shift(ba, bb).is_some() {
                overlaps += 1;
            }
        }
    }
    overlaps
}

pub fn count_edge_crossings(scene: &Scene) -> usize {
    let effect = scene.fold_effect();
    let active_segments: Vec<(u32, u32, Vec2, Vec2)> = scene
        .relations
        .iter()
        .filter_map(|rel| {
            let (u, v) = (rel.from.0, rel.to.0);
            let (iu, iv) = (u as usize, v as usize);
            if u == v || iu >= scene.items.len() || iv >= scene.items.len() {
                return None;
            }
            if !effect.is_shown(rel.from, scene.items[iu].visible)
                || !effect.is_shown(rel.to, scene.items[iv].visible)
            {
                return None;
            }
            Some((
                u,
                v,
                scene.items[iu].transform.translate,
                scene.items[iv].transform.translate,
            ))
        })
        .collect();

    let mut crossings = 0;
    for i in 0..active_segments.len() {
        let (u1, v1, a1, b1) = active_segments[i];
        for &(u2, v2, a2, b2) in &active_segments[(i + 1)..] {
            if u1 == u2 || u1 == v2 || v1 == u2 || v1 == v2 {
                continue;
            }
            if segments_properly_intersect(a1, b1, a2, b2) {
                crossings += 1;
            }
        }
    }
    crossings
}

pub(crate) fn refresh_compiled_projection(
    previous: &crate::projection::CompiledProjection,
    next: &mut crate::projection::CompiledProjection,
    dataset: &crate::projection::ProjectionDataset,
    relationships: &[crate::projection::DisclosedRelationship],
    placement: &IncrementalPlacementSettings,
    relaxation: &Relaxation,
) -> Result<IncrementalReport, Vec<crate::projection::CompileIssue>> {
    if next.placement_reused
        || previous.score.version != next.score.version
        || previous.score.frame != next.score.frame
    {
        return Ok(empty_report());
    }
    let mut surviving = BTreeMap::new();
    let mut added = Vec::new();
    for (occ_id, &new_inst) in &next.instance_by_occurrence {
        if let Some(&old_inst) = previous.instance_by_occurrence.get(occ_id) {
            let old_pos = previous.scene.items[old_inst.0 as usize].transform.translate;
            next.scene.items[new_inst.0 as usize].transform.translate = old_pos;
            surviving.insert(new_inst.0 as usize, old_pos);
        } else {
            added.push(new_inst);
        }
    }
    if surviving.is_empty() || added.is_empty() {
        return Ok(empty_report());
    }

    let _ = crate::projection::relations::route(next, dataset, relationships, None)?;
    let added_set: BTreeSet<u32> = added.iter().map(|id| id.0).collect();
    let default_anchor = InstanceId(*surviving.keys().next().unwrap_or(&0) as u32);
    let mut by_anchor: BTreeMap<u32, Vec<InstanceId>> = BTreeMap::new();
    for &fresh in &added {
        let anchor = next
            .scene
            .relations
            .iter()
            .find_map(|rel| {
                if rel.from == fresh && !added_set.contains(&rel.to.0) {
                    Some(rel.to)
                } else if rel.to == fresh && !added_set.contains(&rel.from.0) {
                    Some(rel.from)
                } else {
                    None
                }
            })
            .unwrap_or(default_anchor);
        by_anchor.entry(anchor.0).or_default().push(fresh);
    }

    let pinned = crate::solve::pinned_instances(&next.score, &next.scene);
    let roles: Vec<(InstanceId, Hold)> = pinned.into_iter().map(|id| (id, Hold::Pinned)).collect();
    let (_, held) = resolve_roles_and_holds(&next.scene, relaxation.role, &roles);
    surviving.retain(|&idx, _| !held[idx]);

    let mut chosen = 0;
    for (anchor_raw, group) in by_anchor {
        let rep = place_neighbors(
            &mut next.scene,
            InstanceId(anchor_raw),
            &group,
            &roles,
            placement,
            relaxation,
        );
        chosen = rep.chosen_direction;
    }
    next.base_scene = next.scene.clone();
    Ok(measure_report(&next.scene, &surviving, chosen))
}

fn empty_report() -> IncrementalReport {
    IncrementalReport {
        existing_count: 0,
        displaced_over_1px: 0,
        displaced_fraction: 0.0,
        max_displacement: 0.0,
        mean_displacement: 0.0,
        chosen_direction: 0,
    }
}

fn snapshot_existing(
    scene: &Scene,
    fold_effect: &sceno::FoldEffect,
    excluded: &BTreeSet<usize>,
    held: &[bool],
) -> BTreeMap<usize, Vec2> {
    scene
        .items
        .iter()
        .enumerate()
        .filter(|(idx, item)| {
            !excluded.contains(idx)
                && !held[*idx]
                && fold_effect.is_shown(InstanceId(*idx as u32), item.visible)
        })
        .map(|(idx, item)| (idx, item.transform.translate))
        .collect()
}

pub(crate) fn measure_report(
    scene: &Scene,
    before: &BTreeMap<usize, Vec2>,
    chosen_direction: usize,
) -> IncrementalReport {
    if before.is_empty() {
        return IncrementalReport {
            chosen_direction,
            ..empty_report()
        };
    }
    let mut displaced_over_1px = 0usize;
    let mut max_displacement = 0.0_f32;
    let mut sum = 0.0_f32;
    for (&idx, &old) in before {
        let now = scene.items[idx].transform.translate;
        let d = crate::math::hypot(now.x - old.x, now.y - old.y);
        if d > 1.0 {
            displaced_over_1px += 1;
        }
        max_displacement = max_displacement.max(d);
        sum += d;
    }
    let existing_count = before.len();
    IncrementalReport {
        existing_count,
        displaced_over_1px,
        displaced_fraction: displaced_over_1px as f32 / existing_count as f32,
        max_displacement,
        mean_displacement: sum / existing_count as f32,
        chosen_direction,
    }
}

#[allow(clippy::too_many_arguments)]
fn score_sectors(
    scene: &Scene,
    anchor_idx: usize,
    radius: f32,
    child_clear: f32,
    neighbor_set: &BTreeSet<usize>,
    role: &[Hold],
    held: &[bool],
    fold_effect: &sceno::FoldEffect,
    placement: &IncrementalPlacementSettings,
) -> Vec<f32> {
    let sectors = usize::from(placement.candidate_sectors);
    let anchor_pos = scene.items[anchor_idx].transform.translate;
    let mut costs = vec![0.0_f32; sectors];
    let probe_size = Size2::new(
        child_clear * 2.0 + placement.item_gap,
        child_clear * 2.0 + placement.item_gap,
    );

    for (s, slot_cost) in costs.iter_mut().enumerate() {
        let angle = core::f32::consts::TAU * (s as f32) / (sectors as f32);
        let (sin, cos) = crate::math::sin_cos(angle);
        let candidate = Vec2::new(anchor_pos.x + cos * radius, anchor_pos.y + sin * radius);
        let probe = Rect::new(
            Vec2::new(
                candidate.x - probe_size.w * 0.5,
                candidate.y - probe_size.h * 0.5,
            ),
            probe_size,
        );

        let mut cost = 0.0_f32;
        for (j, item) in scene.items.iter().enumerate() {
            if j == anchor_idx
                || neighbor_set.contains(&j)
                || !fold_effect.is_shown(InstanceId(j as u32), item.visible)
            {
                continue;
            }
            let pos = item.transform.translate;
            let dist = crate::math::hypot(pos.x - candidate.x, pos.y - candidate.y);
            if dist > radius * 2.5 {
                continue;
            }
            let weight = if held[j] {
                10_000.0
            } else if role[j] == Hold::Anchored {
                1.0 + placement.penalty.prior_tether * 2.0
            } else {
                1.0 + placement.penalty.prior_tether
            };
            if let Some(obs) = placed_bounds(&item.footprint, item.transform) {
                cost += rect_overlap_area(probe, obs) * weight;
            }
            cost += (weight * child_clear) / (dist + 4.0);
        }

        for backdrop in scene
            .backdrops
            .iter()
            .filter(|b| b.collidable && b.space == scene.items[anchor_idx].space)
        {
            if let Some(obs) = placed_bounds(&backdrop.footprint, backdrop.transform) {
                cost += rect_overlap_area(probe, obs) * 10_000.0;
            }
        }

        if placement.crossing_weight > 0.0 {
            for rel in &scene.relations {
                let (u, v) = (rel.from.0 as usize, rel.to.0 as usize);
                if u == anchor_idx
                    || v == anchor_idx
                    || u >= scene.items.len()
                    || v >= scene.items.len()
                    || neighbor_set.contains(&u)
                    || neighbor_set.contains(&v)
                {
                    continue;
                }
                if !fold_effect.is_shown(rel.from, scene.items[u].visible)
                    || !fold_effect.is_shown(rel.to, scene.items[v].visible)
                {
                    continue;
                }
                if segments_properly_intersect(
                    anchor_pos,
                    candidate,
                    scene.items[u].transform.translate,
                    scene.items[v].transform.translate,
                ) {
                    cost += placement.crossing_weight;
                }
            }
        }
        *slot_cost = cost;
    }
    costs
}

fn best_sector_arc(costs: &[f32], span: usize) -> usize {
    let sectors = costs.len();
    let span = span.clamp(1, sectors);
    let mut best_idx = 0;
    let mut best_sum = f32::INFINITY;
    for start in 0..sectors {
        let sum: f32 = (0..span).map(|k| costs[(start + k) % sectors]).sum();
        if sum < best_sum {
            best_sum = sum;
            best_idx = start;
        }
    }
    best_idx
}

fn seed_neighbors_in_arc(
    scene: &mut Scene,
    anchor_pos: Vec2,
    base_radius: f32,
    half_item_span: f32,
    sectors: usize,
    start_sector: usize,
    neighbors: &[InstanceId],
) {
    let chord_step = (half_item_span * 2.1).max(8.0);
    let per_ring =
        ((core::f32::consts::TAU * base_radius / chord_step) as usize).clamp(1, sectors.max(1));
    for (i, id) in neighbors.iter().enumerate() {
        let ring = i / per_ring;
        let slot_in_ring = i % per_ring;
        let radius = base_radius + (ring as f32) * chord_step;
        let sector = (start_sector + slot_in_ring) % sectors;
        let angle = core::f32::consts::TAU * (sector as f32) / (sectors as f32);
        let (sin, cos) = crate::math::sin_cos(angle);
        scene.items[id.0 as usize].transform.translate =
            Vec2::new(anchor_pos.x + cos * radius, anchor_pos.y + sin * radius);
    }
}

fn rect_overlap_area(a: Rect, b: Rect) -> f32 {
    let x0 = a.origin.x.max(b.origin.x);
    let y0 = a.origin.y.max(b.origin.y);
    let x1 = (a.origin.x + a.size.w).min(b.origin.x + b.size.w);
    let y1 = (a.origin.y + a.size.h).min(b.origin.y + b.size.h);
    (x1 - x0).max(0.0) * (y1 - y0).max(0.0)
}

fn segments_properly_intersect(a1: Vec2, b1: Vec2, a2: Vec2, b2: Vec2) -> bool {
    let cross = |o: Vec2, p: Vec2, q: Vec2| {
        (f64::from(p.x) - f64::from(o.x)) * (f64::from(q.y) - f64::from(o.y))
            - (f64::from(p.y) - f64::from(o.y)) * (f64::from(q.x) - f64::from(o.x))
    };
    let d1 = cross(a2, b2, a1);
    let d2 = cross(a2, b2, b1);
    let d3 = cross(a1, b1, a2);
    let d4 = cross(a1, b1, b2);
    ((d1 > 1e-4 && d2 < -1e-4) || (d1 < -1e-4 && d2 > 1e-4))
        && ((d3 > 1e-4 && d4 < -1e-4) || (d3 < -1e-4 && d4 > 1e-4))
}

#[cfg(test)]
#[path = "incremental/tests.rs"]
mod tests;
