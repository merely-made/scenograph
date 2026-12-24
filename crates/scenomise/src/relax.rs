use sceno::{Hold, InstanceId, Rect, Scene, Vec2};
use scenograph::DisplacementPenalty;

#[path = "relax/geometry.rs"]
mod geometry;

pub(crate) use geometry::{
    inflate_rect, item_clearance, linked_pairs, placed_bounds, refresh_bounds_and_relations,
    resolve_residual_overlaps, separating_shift,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Relaxation {
    pub steps: u32,
    pub repulsion: f32,
    pub spring: f32,
    pub rest_length: f32,
    pub role: Hold,
    pub anchor_pull: f32,
    pub damping: f32,
    pub dt: f32,
}

impl Default for Relaxation {
    fn default() -> Self {
        Self {
            steps: 60,
            repulsion: 900.0,
            spring: 0.6,
            rest_length: 40.0,
            role: Hold::Seeded,
            anchor_pull: 0.25,
            damping: 0.82,
            dt: 0.1,
        }
    }
}

impl Relaxation {
    pub fn untethered(mut self) -> Self {
        self.role = Hold::Seeded;
        self
    }

    pub fn anchored(mut self) -> Self {
        self.role = Hold::Anchored;
        self
    }
}

pub fn relax(scene: &mut Scene, settings: &Relaxation) {
    relax_holding(scene, settings, &[]);
}

pub fn relax_holding(scene: &mut Scene, settings: &Relaxation, immovable: &[InstanceId]) {
    let roles: Vec<_> = immovable.iter().map(|i| (*i, Hold::Pinned)).collect();
    relax_roles(scene, settings, &roles);
}

pub fn relax_roles(scene: &mut Scene, settings: &Relaxation, roles: &[(InstanceId, Hold)]) {
    if settings.steps == 0 || scene.items.is_empty() {
        return;
    }
    let (role, held) = resolve_roles_and_holds(scene, settings.role, roles);
    let anchors: Vec<Vec2> = scene
        .items
        .iter()
        .map(|item| item.transform.translate)
        .collect();
    let clearances: Vec<f32> = scene
        .items
        .iter()
        .map(|item| item_clearance(&item.footprint))
        .collect();
    let mut velocities = vec![Vec2::ZERO; scene.items.len()];

    for _ in 0..settings.steps {
        let positions: Vec<Vec2> = scene
            .items
            .iter()
            .map(|item| item.transform.translate)
            .collect();
        let mut forces = vec![Vec2::ZERO; positions.len()];

        if settings.repulsion > 0.0 {
            for a in 0..positions.len() {
                for b in (a + 1)..positions.len() {
                    let delta = Vec2::new(
                        positions[b].x - positions[a].x,
                        positions[b].y - positions[a].y,
                    );
                    let touching = (clearances[a] + clearances[b]).max(1.0);
                    let distance = crate::math::hypot(delta.x, delta.y);
                    if distance < 1e-4 {
                        forces[a].x -= settings.repulsion;
                        forces[b].x += settings.repulsion;
                        continue;
                    }
                    let max_push = settings.repulsion * touching;
                    let push = (max_push / (distance * distance)).min(max_push);
                    let (ux, uy) = (delta.x / distance, delta.y / distance);
                    forces[a].x -= ux * push;
                    forces[a].y -= uy * push;
                    forces[b].x += ux * push;
                    forces[b].y += uy * push;
                }
            }
            apply_backdrop_repulsion(scene, settings.repulsion, &mut forces, None);
        }

        if settings.spring > 0.0 {
            for relation in &scene.relations {
                let (a, b) = (relation.from.0 as usize, relation.to.0 as usize);
                if a == b || a >= positions.len() || b >= positions.len() {
                    continue;
                }
                let delta = Vec2::new(
                    positions[b].x - positions[a].x,
                    positions[b].y - positions[a].y,
                );
                let distance = crate::math::hypot(delta.x, delta.y);
                if distance < 1e-4 {
                    continue;
                }
                let weight = relation.weight.unwrap_or(1.0).clamp(0.0, 1.0).max(0.05);
                let pull = settings.spring * weight * (distance - settings.rest_length);
                let (ux, uy) = (delta.x / distance, delta.y / distance);
                forces[a].x += ux * pull;
                forces[a].y += uy * pull;
                forces[b].x -= ux * pull;
                forces[b].y -= uy * pull;
            }
        }

        if settings.anchor_pull > 0.0 {
            for (index, anchor) in anchors.iter().enumerate() {
                if role[index] != Hold::Anchored {
                    continue;
                }
                forces[index].x += (anchor.x - positions[index].x) * settings.anchor_pull;
                forces[index].y += (anchor.y - positions[index].y) * settings.anchor_pull;
            }
        }

        integrate_step(&mut scene.items, &held, &forces, &mut velocities, settings);
    }

    restore_anchored_home(&mut scene.items, &role, &held, &anchors);
    refresh_bounds_and_relations(scene);
}

pub fn relax_incremental(
    scene: &mut Scene,
    settings: &Relaxation,
    penalty: &DisplacementPenalty,
    roles: &[(InstanceId, Hold)],
    fresh_instances: &[InstanceId],
) {
    relax_incremental_with_unlocked(scene, settings, penalty, roles, fresh_instances, &[]);
}

pub(crate) fn relax_incremental_with_unlocked(
    scene: &mut Scene,
    settings: &Relaxation,
    penalty: &DisplacementPenalty,
    roles: &[(InstanceId, Hold)],
    fresh_instances: &[InstanceId],
    extra_unlocked: &[InstanceId],
) {
    if settings.steps == 0 || scene.items.is_empty() || fresh_instances.is_empty() {
        return;
    }
    let penalty = penalty.sanitized();
    let count = scene.items.len();
    let fold_effect = scene.fold_effect();
    let active: Vec<bool> = scene
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| fold_effect.is_shown(InstanceId(i as u32), item.visible))
        .collect();
    let (role, held) = resolve_roles_and_holds(scene, settings.role, roles);
    let mut is_fresh = vec![false; count];
    for id in fresh_instances {
        let idx = id.0 as usize;
        if idx < count && active[idx] {
            is_fresh[idx] = true;
        }
    }
    if !is_fresh.iter().any(|&f| f) {
        return;
    }

    let anchors: Vec<Vec2> = scene
        .items
        .iter()
        .map(|item| item.transform.translate)
        .collect();
    let clearances: Vec<f32> = scene
        .items
        .iter()
        .map(|item| item_clearance(&item.footprint))
        .collect();
    let mut frozen = compute_frozen_outside(&anchors, &clearances, &active, &is_fresh, penalty);
    for id in extra_unlocked {
        let idx = id.0 as usize;
        if idx < count && active[idx] {
            frozen[idx] = false;
        }
    }
    let mut locked: Vec<bool> = (0..count)
        .map(|i| held[i] || frozen[i] || !active[i])
        .collect();
    let mut velocities = vec![Vec2::ZERO; count];

    for _ in 0..settings.steps {
        let state = IncrementalStep {
            settings,
            penalty: &penalty,
            role: &role,
            active: &active,
            is_fresh: &is_fresh,
            locked: &locked,
            anchors: &anchors,
            clearances: &clearances,
        };
        let forces = incremental_forces(scene, &state, &velocities);
        integrate_step(&mut scene.items, &locked, &forces, &mut velocities, settings);
    }

    restore_anchored_home(&mut scene.items, &role, &held, &anchors);
    let immovable: Vec<bool> = (0..count)
        .map(|i| held[i] || role[i] == Hold::Anchored || !active[i])
        .collect();
    for i in 0..count {
        if immovable[i] {
            locked[i] = true;
        }
    }
    resolve_residual_overlaps(scene, &active, &mut locked, &immovable, &is_fresh);
    refresh_bounds_and_relations(scene);
}

pub(crate) fn resolve_roles_and_holds(
    scene: &Scene,
    default_role: Hold,
    roles: &[(InstanceId, Hold)],
) -> (Vec<Hold>, Vec<bool>) {
    let mut role = vec![default_role; scene.items.len()];
    for (instance, hold) in roles {
        if let Some(slot) = role.get_mut(instance.0 as usize) {
            *slot = *hold;
        }
    }
    let mut held: Vec<bool> = role.iter().map(|r| *r == Hold::Pinned).collect();
    for honored in &scene.honored_holds {
        if let Some(slot) = held.get_mut(honored.instance.0 as usize) {
            *slot = true;
        }
    }
    (role, held)
}

fn compute_frozen_outside(
    anchors: &[Vec2],
    clearances: &[f32],
    active: &[bool],
    is_fresh: &[bool],
    penalty: DisplacementPenalty,
) -> Vec<bool> {
    let fresh: Vec<usize> = (0..anchors.len()).filter(|&i| is_fresh[i]).collect();
    (0..anchors.len())
        .map(|i| {
            if !active[i] || is_fresh[i] {
                return false;
            }
            !fresh.iter().any(|&f| {
                let reach =
                    clearances[f].max(16.0) * (1.0 + penalty.active_horizon) + clearances[i];
                let dx = anchors[i].x - anchors[f].x;
                let dy = anchors[i].y - anchors[f].y;
                crate::math::hypot(dx, dy) <= reach
            })
        })
        .collect()
}

struct IncrementalStep<'a> {
    settings: &'a Relaxation,
    penalty: &'a DisplacementPenalty,
    role: &'a [Hold],
    active: &'a [bool],
    is_fresh: &'a [bool],
    locked: &'a [bool],
    anchors: &'a [Vec2],
    clearances: &'a [f32],
}

fn incremental_forces(
    scene: &Scene,
    step: &IncrementalStep<'_>,
    velocities: &[Vec2],
) -> Vec<Vec2> {
    let positions: Vec<Vec2> = scene
        .items
        .iter()
        .map(|item| item.transform.translate)
        .collect();
    let bounds: Vec<Option<Rect>> = scene
        .items
        .iter()
        .map(|item| placed_bounds(&item.footprint, item.transform))
        .collect();
    let mut forces = vec![Vec2::ZERO; positions.len()];
    let mut overlapped = vec![false; positions.len()];

    if step.settings.repulsion > 0.0 {
        for a in 0..positions.len() {
            if !step.active[a] {
                continue;
            }
            for b in (a + 1)..positions.len() {
                if !step.active[b] || (step.locked[a] && step.locked[b]) {
                    continue;
                }
                if let (Some(ba), Some(bb)) = (bounds[a], bounds[b])
                    && let Some(shift) =
                        separating_shift(inflate_rect(ba, 2.0), inflate_rect(bb, 2.0))
                {
                    overlapped[a] = true;
                    overlapped[b] = true;
                    let scale = step.settings.repulsion
                        / (step.clearances[a] + step.clearances[b]).max(8.0);
                    forces[a].x += shift.x * scale;
                    forces[a].y += shift.y * scale;
                    forces[b].x -= shift.x * scale;
                    forces[b].y -= shift.y * scale;
                    continue;
                }
                if !step.is_fresh[a]
                    && !step.is_fresh[b]
                    && positions[a] == step.anchors[a]
                    && positions[b] == step.anchors[b]
                {
                    continue;
                }
                let touching = (step.clearances[a] + step.clearances[b]).max(1.0);
                let cutoff = touching * 1.45;
                let delta =
                    Vec2::new(positions[b].x - positions[a].x, positions[b].y - positions[a].y);
                let distance = crate::math::hypot(delta.x, delta.y);
                if distance >= cutoff {
                    continue;
                }
                if distance < 1e-4 {
                    forces[a].x -= step.settings.repulsion;
                    forces[b].x += step.settings.repulsion;
                    continue;
                }
                let falloff = 1.0 - distance / cutoff;
                let max_push = step.settings.repulsion * touching;
                let push = (max_push / (distance * distance)).min(max_push) * falloff;
                let (ux, uy) = (delta.x / distance, delta.y / distance);
                forces[a].x -= ux * push;
                forces[a].y -= uy * push;
                forces[b].x += ux * push;
                forces[b].y += uy * push;
            }
        }
        apply_backdrop_repulsion(scene, step.settings.repulsion, &mut forces, Some(step.locked));
    }

    if step.settings.spring > 0.0 {
        for relation in &scene.relations {
            let (a, b) = (relation.from.0 as usize, relation.to.0 as usize);
            if a == b
                || a >= positions.len()
                || b >= positions.len()
                || !step.active[a]
                || !step.active[b]
                || (!step.is_fresh[a] && !step.is_fresh[b])
            {
                continue;
            }
            let delta =
                Vec2::new(positions[b].x - positions[a].x, positions[b].y - positions[a].y);
            let distance = crate::math::hypot(delta.x, delta.y);
            if distance < 1e-4 {
                continue;
            }
            let weight = relation.weight.unwrap_or(1.0).clamp(0.0, 1.0).max(0.05);
            let pull = step.settings.spring * weight * (distance - step.settings.rest_length);
            let (ux, uy) = (delta.x / distance, delta.y / distance);
            forces[a].x += ux * pull;
            forces[a].y += uy * pull;
            forces[b].x -= ux * pull;
            forces[b].y -= uy * pull;
        }
    }

    apply_tethers_and_deadzone(&mut forces, &positions, velocities, &overlapped, step);
    forces
}

fn apply_tethers_and_deadzone(
    forces: &mut [Vec2],
    positions: &[Vec2],
    velocities: &[Vec2],
    overlapped: &[bool],
    step: &IncrementalStep<'_>,
) {
    for (i, force) in forces.iter_mut().enumerate() {
        if step.locked[i] {
            continue;
        }
        match step.role[i] {
            Hold::Anchored if step.settings.anchor_pull > 0.0 => {
                force.x += (step.anchors[i].x - positions[i].x) * step.settings.anchor_pull;
                force.y += (step.anchors[i].y - positions[i].y) * step.settings.anchor_pull;
            },
            Hold::Seeded if !step.is_fresh[i] => {
                if step.penalty.prior_tether > 0.0 {
                    force.x += (step.anchors[i].x - positions[i].x) * step.penalty.prior_tether;
                    force.y += (step.anchors[i].y - positions[i].y) * step.penalty.prior_tether;
                }
                let at_rest = positions[i] == step.anchors[i] && velocities[i] == Vec2::ZERO;
                if at_rest
                    && !overlapped[i]
                    && crate::math::hypot(force.x, force.y) < step.penalty.static_deadzone
                {
                    *force = Vec2::ZERO;
                }
            },
            _ => {},
        }
    }
}

fn apply_backdrop_repulsion(
    scene: &Scene,
    repulsion: f32,
    forces: &mut [Vec2],
    locked: Option<&[bool]>,
) {
    for (index, item) in scene.items.iter().enumerate() {
        if locked.is_some_and(|l| l[index]) {
            continue;
        }
        let Some(item_bounds) = placed_bounds(&item.footprint, item.transform) else {
            continue;
        };
        for backdrop in scene
            .backdrops
            .iter()
            .filter(|backdrop| backdrop.collidable && backdrop.space == item.space)
        {
            let Some(obstacle) = placed_bounds(&backdrop.footprint, backdrop.transform) else {
                continue;
            };
            let Some(shift) = separating_shift(item_bounds, obstacle) else {
                continue;
            };
            let extent = obstacle.size.w.max(obstacle.size.h).max(1.0);
            let strength = repulsion / extent;
            forces[index].x += shift.x * strength;
            forces[index].y += shift.y * strength;
        }
    }
}

fn integrate_step(
    items: &mut [sceno::ProjectedItem],
    held: &[bool],
    forces: &[Vec2],
    velocities: &mut [Vec2],
    settings: &Relaxation,
) {
    for (index, item) in items.iter_mut().enumerate() {
        if held[index] {
            continue;
        }
        velocities[index].x =
            (velocities[index].x + forces[index].x * settings.dt) * settings.damping;
        velocities[index].y =
            (velocities[index].y + forces[index].y * settings.dt) * settings.damping;
        item.transform.translate.x += velocities[index].x * settings.dt;
        item.transform.translate.y += velocities[index].y * settings.dt;
    }
}

fn restore_anchored_home(
    items: &mut [sceno::ProjectedItem],
    role: &[Hold],
    held: &[bool],
    anchors: &[Vec2],
) {
    for (index, item) in items.iter_mut().enumerate() {
        if role[index] == Hold::Anchored && !held[index] {
            item.transform.translate = anchors[index];
        }
    }
}

#[cfg(test)]
#[path = "relax/tests.rs"]
mod tests;
