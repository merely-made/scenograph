use std::collections::{BTreeMap, BTreeSet};

use sceno::{Footprint, InstanceId, Rect, Scene, Size2, Vec2};
use scenograph::FocusSettings;
use scenomise::IncrementalReport;

use super::{FocusCandidate, FocusPull, FocusReason};

pub(super) fn resolve_visible_key<K: Ord + Clone>(
    scene: &Scene,
    instances_by_key: &BTreeMap<K, InstanceId>,
    key_by_inst: &BTreeMap<u32, K>,
    fold_effect: &sceno::FoldEffect,
    key: &K,
) -> Option<K> {
    let &inst = instances_by_key.get(key)?;
    let idx = inst.0 as usize;
    if idx >= scene.items.len() || !scene.items[idx].visible {
        return None;
    }
    if let Some(fold_idx) = fold_effect.folded_by(inst) {
        let stand_in = scene.folds.get(fold_idx as usize)?.stand_in_member()?;
        let stand_idx = stand_in.0 as usize;
        if stand_idx < scene.items.len() && scene.items[stand_idx].visible {
            return key_by_inst.get(&stand_in.0).cloned();
        }
        return None;
    }
    Some(key.clone())
}

pub(super) fn select_pulled_candidates<K: Ord + Clone>(
    scene: &Scene,
    instances_by_key: &BTreeMap<K, InstanceId>,
    key_by_inst: &BTreeMap<u32, K>,
    fold_effect: &sceno::FoldEffect,
    roots: &BTreeSet<K>,
    candidates: impl IntoIterator<Item = FocusCandidate<K>>,
    settings: &FocusSettings,
) -> Vec<(K, FocusReason)> {
    let mut best: BTreeMap<K, FocusReason> = BTreeMap::new();
    for candidate in candidates {
        if let FocusReason::Affinity { score } = candidate.reason
            && (!score.is_finite() || score < settings.min_affinity)
        {
            continue;
        }
        let Some(visible_key) = resolve_visible_key(
            scene,
            instances_by_key,
            key_by_inst,
            fold_effect,
            &candidate.key,
        ) else {
            continue;
        };
        if roots.contains(&visible_key) {
            continue;
        }
        match best.get(&visible_key) {
            Some(existing) if reason_priority(existing) >= reason_priority(&candidate.reason) => {},
            _ => {
                best.insert(visible_key, candidate.reason);
            },
        }
    }
    let mut ordered: Vec<(K, FocusReason)> = best.into_iter().collect();
    ordered.sort_by(|a, b| {
        reason_priority(&b.1)
            .total_cmp(&reason_priority(&a.1))
            .then_with(|| a.0.cmp(&b.0))
    });
    ordered.truncate(settings.max_pulled);
    ordered
}

fn reason_priority(reason: &FocusReason) -> f32 {
    match reason {
        FocusReason::DirectRelation { .. } => 2.0,
        FocusReason::Affinity { score } => score.clamp(0.0, 1.0),
    }
}

pub(super) fn assign_focus_ring<K: Ord + Clone>(
    scene: &Scene,
    instances_by_key: &BTreeMap<K, InstanceId>,
    roots: &BTreeSet<K>,
    pulled: Vec<(K, FocusReason)>,
    pre_focus_home: &BTreeMap<K, Vec2>,
    settings: &FocusSettings,
) -> (BTreeMap<K, FocusPull>, Vec2, f32) {
    if roots.is_empty() {
        return (BTreeMap::new(), Vec2::ZERO, 0.0);
    }
    let mut sum = Vec2::ZERO;
    let mut count = 0usize;
    for r in roots {
        if let Some(&pos) = pre_focus_home.get(r) {
            sum.x += pos.x;
            sum.y += pos.y;
            count += 1;
        }
    }
    let center = if count > 0 {
        Vec2::new(sum.x / count as f32, sum.y / count as f32)
    } else {
        Vec2::ZERO
    };
    let mut root_reach = 16.0_f32;
    for r in roots {
        if let Some(&pos) = pre_focus_home.get(r)
            && let Some(&inst) = instances_by_key.get(r)
        {
            let clear = clearance(&scene.items[inst.0 as usize].footprint).max(8.0);
            let d = libm::hypotf(pos.x - center.x, pos.y - center.y) + clear;
            root_reach = root_reach.max(d);
        }
    }
    if pulled.is_empty() {
        return (BTreeMap::new(), center, root_reach);
    }

    let max_pull_clear = pulled
        .iter()
        .filter_map(|(k, _)| instances_by_key.get(k))
        .map(|id| clearance(&scene.items[id.0 as usize].footprint))
        .fold(12.0_f32, f32::max);
    let ring_step = max_pull_clear * 2.0 + settings.ring_gap;
    let first_radius = root_reach + max_pull_clear + settings.ring_gap;
    let per_ring =
        ((core::f32::consts::TAU * first_radius / ring_step.max(8.0)) as usize).max(4);

    let mut out = BTreeMap::new();
    let mut outer_reach = first_radius + max_pull_clear;
    for (idx, (key, reason)) in pulled.into_iter().enumerate() {
        let ring = idx / per_ring;
        let slot_in_ring = idx % per_ring;
        let in_this_ring = per_ring.min(idx - slot_in_ring + per_ring).max(1);
        let radius = first_radius + (ring as f32) * ring_step;
        outer_reach = outer_reach.max(radius + max_pull_clear);
        let angle = core::f32::consts::TAU * (slot_in_ring as f32) / (in_this_ring as f32);
        let (sin, cos) = libm::sincosf(angle);
        let slot = Vec2::new(center.x + cos * radius, center.y + sin * radius);
        out.insert(key, FocusPull { reason, slot });
    }
    (out, center, outer_reach)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn part_ambient_items<K: Ord + Clone>(
    scene: &Scene,
    instances_by_key: &BTreeMap<K, InstanceId>,
    roots: &BTreeSet<K>,
    pulled: &BTreeMap<K, FocusPull>,
    center: Vec2,
    focus_radius: f32,
    margin: f32,
    transient: &mut BTreeMap<K, Vec2>,
) -> BTreeSet<K> {
    let mut parted = BTreeSet::new();
    if roots.is_empty() {
        return parted;
    }
    for (key, pos) in transient.iter_mut() {
        if roots.contains(key) || pulled.contains_key(key) {
            continue;
        }
        let item_clear = instances_by_key
            .get(key)
            .and_then(|id| scene.items.get(id.0 as usize))
            .map_or(12.0, |item| clearance(&item.footprint));
        let min_dist = focus_radius + margin + item_clear;
        let dx = pos.x - center.x;
        let dy = pos.y - center.y;
        let dist = libm::hypotf(dx, dy);
        if dist < min_dist {
            let (ux, uy) = if dist > 1e-4 {
                (dx / dist, dy / dist)
            } else {
                (1.0, 0.0)
            };
            *pos = Vec2::new(center.x + ux * min_dist, center.y + uy * min_dist);
            parted.insert(key.clone());
        }
    }
    parted
}

pub(super) fn translate_hidden_fold_members(scene: &mut Scene, stand_in: InstanceId, delta: Vec2) {
    let Some(fold) = scene
        .folds
        .iter()
        .find(|f| f.stand_in_member() == Some(stand_in))
        .cloned()
    else {
        return;
    };
    for hidden in fold.hidden() {
        let idx = hidden.0 as usize;
        if idx < scene.items.len() {
            scene.items[idx].transform.translate.x += delta.x;
            scene.items[idx].transform.translate.y += delta.y;
        }
    }
}

pub(super) fn has_committed_collision(
    scene: &Scene,
    committed: &[InstanceId],
    pad: f32,
) -> bool {
    let effect = scene.fold_effect();
    let committed_set: BTreeSet<u32> = committed.iter().map(|id| id.0).collect();
    for &c in committed {
        let ci = c.0 as usize;
        if ci >= scene.items.len() || !effect.is_shown(c, scene.items[ci].visible) {
            continue;
        }
        let Some(bc) = item_rect(scene, ci, pad) else {
            continue;
        };
        for j in 0..scene.items.len() {
            if j == ci
                || committed_set.contains(&(j as u32))
                || !effect.is_shown(InstanceId(j as u32), scene.items[j].visible)
            {
                continue;
            }
            if let Some(bj) = item_rect(scene, j, pad)
                && rects_overlap(bc, bj)
            {
                return true;
            }
        }
    }
    false
}

pub(super) fn snapshot_uncommitted(
    scene: &Scene,
    committed: &[InstanceId],
) -> BTreeMap<usize, Vec2> {
    let effect = scene.fold_effect();
    let committed_set: BTreeSet<usize> = committed.iter().map(|id| id.0 as usize).collect();
    scene
        .items
        .iter()
        .enumerate()
        .filter(|(i, item)| {
            !committed_set.contains(i) && effect.is_shown(InstanceId(*i as u32), item.visible)
        })
        .map(|(i, item)| (i, item.transform.translate))
        .collect()
}

pub(super) fn measure_exit_collisions(
    scene: &Scene,
    before: &BTreeMap<usize, Vec2>,
) -> IncrementalReport {
    if before.is_empty() {
        return IncrementalReport {
            existing_count: 0,
            displaced_over_1px: 0,
            displaced_fraction: 0.0,
            max_displacement: 0.0,
            mean_displacement: 0.0,
            chosen_direction: 0,
        };
    }
    let mut over_1px = 0usize;
    let mut max_d = 0.0_f32;
    let mut sum = 0.0_f32;
    for (&idx, &old) in before {
        let now = scene.items[idx].transform.translate;
        let d = libm::hypotf(now.x - old.x, now.y - old.y);
        if d > 1.0 {
            over_1px += 1;
        }
        max_d = max_d.max(d);
        sum += d;
    }
    let n = before.len();
    IncrementalReport {
        existing_count: n,
        displaced_over_1px: over_1px,
        displaced_fraction: over_1px as f32 / n as f32,
        max_displacement: max_d,
        mean_displacement: sum / n as f32,
        chosen_direction: 0,
    }
}

fn clearance(footprint: &Footprint) -> f32 {
    footprint
        .bounds()
        .map_or(0.0, |b| b.size.w.max(b.size.h) * 0.5)
}

fn item_rect(scene: &Scene, idx: usize, pad: f32) -> Option<Rect> {
    let item = &scene.items[idx];
    let local = item.footprint.bounds()?;
    let t = item.transform.translate;
    Some(Rect::new(
        Vec2::new(t.x + local.origin.x - pad, t.y + local.origin.y - pad),
        Size2::new(
            (local.size.w + pad * 2.0).max(0.0),
            (local.size.h + pad * 2.0).max(0.0),
        ),
    ))
}

fn rects_overlap(a: Rect, b: Rect) -> bool {
    a.origin.x + a.size.w > b.origin.x
        && b.origin.x + b.size.w > a.origin.x
        && a.origin.y + a.size.h > b.origin.y
        && b.origin.y + b.size.h > a.origin.y
}
