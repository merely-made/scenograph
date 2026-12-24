use std::collections::{BTreeMap, BTreeSet};

use sceno::{Fold, Hold, InstanceId, Scene, Vec2};
use scenograph::attention::AttentionBook;
use scenograph::{
    FocusSettings, IncrementalPlacementSettings, OccurrenceKey, PinScope, ScopedPinBook,
    ScopedPinError,
};
use scenomise::{IncrementalReport, Relaxation, UnfoldError, relax_incremental, unfold_corridor};
use scenotime::{ReturnMotion, ReturnMotionSettings, ReturnMotionTick};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EncodedAxes {
    pub x: bool,
    pub y: bool,
}

impl EncodedAxes {
    pub const NONE: Self = Self { x: false, y: false };
}

#[derive(Clone, Debug, PartialEq)]
pub enum FocusReason {
    DirectRelation { family: Option<String> },
    Affinity { score: f32 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct FocusCandidate<K> {
    pub key: K,
    pub reason: FocusReason,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FocusPull {
    pub reason: FocusReason,
    pub slot: Vec2,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FocusTouch {
    Untouched,
    Dragged(Vec2),
    Pinned { at: Vec2, scope: PinScope },
    Linked,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FocusEditError {
    UnknownOccurrence,
    HiddenByFold { fold_index: u32 },
    AxesEncoded,
    NonFiniteCoordinate,
    Pin(ScopedPinError),
}

impl std::fmt::Display for FocusEditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownOccurrence => f.write_str("occurrence is absent from the focus session"),
            Self::HiddenByFold { fold_index } => {
                write!(f, "occurrence is hidden inside fold {fold_index}")
            },
            Self::AxesEncoded => f.write_str("both axes are data-encoded and cannot be dragged"),
            Self::NonFiniteCoordinate => f.write_str("target coordinate must be finite"),
            Self::Pin(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for FocusEditError {}

#[derive(Clone, Debug, PartialEq)]
pub struct FocusExitMotion<K: Ord> {
    items: BTreeMap<K, (Vec2, ReturnMotion)>,
}

impl<K: Ord> FocusExitMotion<K> {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn position_of(&self, key: &K, fallback: Vec2) -> Vec2 {
        match self.items.get(key) {
            Some((home, motion)) => {
                let (ox, oy) = motion.offset();
                Vec2::new(home.x + ox, home.y + oy)
            },
            None => fallback,
        }
    }

    pub fn tick(&mut self, dt: f32, reduced_motion: bool) -> ReturnMotionTick {
        let mut changed = false;
        let mut active = false;
        for (_, motion) in self.items.values_mut() {
            let step = motion.tick(dt, reduced_motion);
            changed |= step.changed;
            active |= step.active;
        }
        ReturnMotionTick { changed, active }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FocusExitOutcome<K: Ord> {
    pub motions: FocusExitMotion<K>,
    pub collision_report: Option<IncrementalReport>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FocusSession<K: Ord> {
    pub roots: BTreeSet<K>,
    pub pulled: BTreeMap<K, FocusPull>,
    pub parted_ambient: BTreeSet<K>,
    pub pre_focus_home: BTreeMap<K, Vec2>,
    pub touches: BTreeMap<K, FocusTouch>,
    transient: BTreeMap<K, Vec2>,
}

impl<K: Ord + Clone> FocusSession<K> {
    pub fn enter(
        base_scene: &Scene,
        instances_by_key: &BTreeMap<K, InstanceId>,
        roots: impl IntoIterator<Item = K>,
        candidates: impl IntoIterator<Item = FocusCandidate<K>>,
        attention: &mut AttentionBook<K>,
        settings: &FocusSettings,
    ) -> Self {
        let settings = settings.sanitized();
        let fold_effect = base_scene.fold_effect();
        let key_by_inst: BTreeMap<u32, K> = instances_by_key
            .iter()
            .map(|(k, id)| (id.0, k.clone()))
            .collect();

        let mut pre_focus_home = BTreeMap::new();
        for (key, &inst) in instances_by_key {
            let idx = inst.0 as usize;
            if idx < base_scene.items.len()
                && fold_effect.is_shown(inst, base_scene.items[idx].visible)
            {
                pre_focus_home.insert(key.clone(), base_scene.items[idx].transform.translate);
            }
        }

        let resolved_roots: BTreeSet<K> = roots
            .into_iter()
            .filter_map(|k| {
                resolve_visible_key(base_scene, instances_by_key, &key_by_inst, &fold_effect, &k)
            })
            .collect();

        let pulled_reasons = select_pulled_candidates(
            base_scene,
            instances_by_key,
            &key_by_inst,
            &fold_effect,
            &resolved_roots,
            candidates,
            &settings,
        );

        let mut transient = pre_focus_home.clone();
        let (pulled, focus_center, focus_radius) = assign_focus_ring(
            base_scene,
            instances_by_key,
            &resolved_roots,
            pulled_reasons,
            &pre_focus_home,
            &settings,
        );
        for (key, pull) in &pulled {
            transient.insert(key.clone(), pull.slot);
        }

        let parted_ambient = part_ambient_items(
            base_scene,
            instances_by_key,
            &resolved_roots,
            &pulled,
            focus_center,
            focus_radius,
            settings.ambient_parting_margin,
            &mut transient,
        );

        let touches = pre_focus_home
            .keys()
            .map(|k| (k.clone(), FocusTouch::Untouched))
            .collect();

        attention.select(resolved_roots.iter().cloned());
        attention.set_suggested(pulled.keys().cloned());

        Self {
            roots: resolved_roots,
            pulled,
            parted_ambient,
            pre_focus_home,
            touches,
            transient,
        }
    }

    pub fn pan_or_inspect(&self) -> usize {
        self.transient.len()
    }

    pub fn transient_position(&self, key: &K) -> Option<Vec2> {
        self.transient.get(key).copied()
    }

    pub fn transient_positions(&self) -> &BTreeMap<K, Vec2> {
        &self.transient
    }

    /// Moves a visible occurrence within the active focus session, respecting `encoded_axes`.
    ///
    /// # Errors
    ///
    /// Returns [`FocusEditError`] if `to` is non-finite, both axes are encoded, or `key` is
    /// absent from the visible focus session.
    pub fn drag(
        &mut self,
        key: &K,
        to: Vec2,
        encoded_axes: EncodedAxes,
    ) -> Result<Vec2, FocusEditError> {
        if !to.x.is_finite() || !to.y.is_finite() {
            return Err(FocusEditError::NonFiniteCoordinate);
        }
        if encoded_axes.x && encoded_axes.y {
            return Err(FocusEditError::AxesEncoded);
        }
        let Some(&current) = self.transient.get(key) else {
            return Err(FocusEditError::UnknownOccurrence);
        };
        let constrained = Vec2::new(
            if encoded_axes.x { current.x } else { to.x },
            if encoded_axes.y { current.y } else { to.y },
        );
        self.transient.insert(key.clone(), constrained);
        self.touches
            .insert(key.clone(), FocusTouch::Dragged(constrained));
        Ok(constrained)
    }

    /// Marks `key` as newly linked during the focus session so its current transient placement
    /// commits on exit.
    ///
    /// # Errors
    ///
    /// Returns [`FocusEditError::UnknownOccurrence`] if `key` is not in the visible session.
    pub fn mark_linked(&mut self, key: &K) -> Result<(), FocusEditError> {
        if !self.transient.contains_key(key) {
            return Err(FocusEditError::UnknownOccurrence);
        }
        self.touches.insert(key.clone(), FocusTouch::Linked);
        Ok(())
    }

    /// Expands `base_scene.folds[fold_index]` in place using [`scenomise::unfold_corridor`],
    /// recording the previous fold list onto `fold_undo` and admitting revealed occurrences into
    /// the active focus session.
    ///
    /// # Errors
    ///
    /// Returns [`UnfoldError`] if `fold_index` is out of bounds or invalid.
    #[allow(clippy::too_many_arguments)]
    pub fn expand_fold_in_focus(
        &mut self,
        base_scene: &mut Scene,
        instances_by_key: &BTreeMap<K, InstanceId>,
        fold_index: usize,
        roles: &[(InstanceId, Hold)],
        placement: &IncrementalPlacementSettings,
        relaxation: &Relaxation,
        fold_undo: &mut Vec<Vec<Fold>>,
    ) -> Result<IncrementalReport, UnfoldError> {
        if fold_index >= base_scene.folds.len() {
            return Err(UnfoldError::FoldOutOfBounds {
                index: fold_index,
                count: base_scene.folds.len(),
            });
        }
        let prior_folds = base_scene.folds.clone();
        let revealed: Vec<InstanceId> = base_scene.folds[fold_index].hidden().collect();
        let report = unfold_corridor(base_scene, fold_index, roles, placement, relaxation)?;
        fold_undo.push(prior_folds);

        let key_by_inst: BTreeMap<u32, K> = instances_by_key
            .iter()
            .map(|(k, id)| (id.0, k.clone()))
            .collect();
        let effect = base_scene.fold_effect();
        for (key, &inst) in instances_by_key {
            let idx = inst.0 as usize;
            if idx >= base_scene.items.len()
                || !effect.is_shown(inst, base_scene.items[idx].visible)
            {
                continue;
            }
            let base_pos = base_scene.items[idx].transform.translate;
            if matches!(self.touches.get(key), None | Some(FocusTouch::Untouched)) {
                self.pre_focus_home.insert(key.clone(), base_pos);
            }
        }
        for inst in revealed {
            if let Some(key) = key_by_inst.get(&inst.0) {
                let pos = base_scene.items[inst.0 as usize].transform.translate;
                self.pre_focus_home.insert(key.clone(), pos);
                self.transient.insert(key.clone(), pos);
                self.touches.insert(key.clone(), FocusTouch::Untouched);
            }
        }
        Ok(report)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn exit(
        self,
        base_scene: &mut Scene,
        instances_by_key: &BTreeMap<K, InstanceId>,
        base_roles: &[(InstanceId, Hold)],
        attention: &mut AttentionBook<K>,
        placement: &IncrementalPlacementSettings,
        relaxation: &Relaxation,
        motion_settings: ReturnMotionSettings,
    ) -> FocusExitOutcome<K> {
        attention.set_suggested([]);
        let mut committed_instances = Vec::new();
        let mut temp_roles: BTreeMap<u32, Hold> =
            base_roles.iter().map(|(id, h)| (id.0, *h)).collect();

        for (key, &home) in &self.pre_focus_home {
            let Some(&inst) = instances_by_key.get(key) else {
                continue;
            };
            let idx = inst.0 as usize;
            if idx >= base_scene.items.len() {
                continue;
            }
            let touch = self.touches.get(key).unwrap_or(&FocusTouch::Untouched);
            let target = match touch {
                FocusTouch::Untouched => home,
                FocusTouch::Dragged(at) => {
                    committed_instances.push(inst);
                    temp_roles.insert(inst.0, Hold::Pinned);
                    *at
                },
                FocusTouch::Pinned { at, .. } => {
                    committed_instances.push(inst);
                    temp_roles.insert(inst.0, Hold::Pinned);
                    *at
                },
                FocusTouch::Linked => {
                    let at = self.transient.get(key).copied().unwrap_or(home);
                    committed_instances.push(inst);
                    temp_roles.insert(inst.0, Hold::Pinned);
                    at
                },
            };
            let delta = Vec2::new(target.x - home.x, target.y - home.y);
            base_scene.items[idx].transform.translate = target;
            if delta != Vec2::ZERO {
                translate_hidden_fold_members(base_scene, inst, delta);
            }
        }

        let collision_report = if !committed_instances.is_empty()
            && has_committed_collision(base_scene, &committed_instances, placement.item_gap * 0.5)
        {
            let before_returnees = snapshot_uncommitted(base_scene, &committed_instances);
            let role_vec: Vec<(InstanceId, Hold)> = temp_roles
                .into_iter()
                .map(|(raw, h)| (InstanceId(raw), h))
                .collect();
            relax_incremental(
                base_scene,
                relaxation,
                &placement.penalty,
                &role_vec,
                &committed_instances,
            );
            Some(measure_exit_collisions(base_scene, &before_returnees))
        } else {
            None
        };

        let mut motions = BTreeMap::new();
        for (key, &from) in &self.transient {
            let Some(&inst) = instances_by_key.get(key) else {
                continue;
            };
            let idx = inst.0 as usize;
            if idx >= base_scene.items.len() {
                continue;
            }
            let to = base_scene.items[idx].transform.translate;
            if to != from {
                let mut rm = ReturnMotion::new(motion_settings);
                rm.begin();
                rm.move_to((from.x - to.x, from.y - to.y));
                rm.end();
                motions.insert(key.clone(), (to, rm));
            }
        }

        FocusExitOutcome {
            motions: FocusExitMotion { items: motions },
            collision_report,
        }
    }
}

impl FocusSession<OccurrenceKey> {
    /// Records an occurrence-scoped or source-scoped pin inside Focus under `occurrence-pins`
    /// precedence rules (`D1`, `D2`).
    ///
    /// # Errors
    ///
    /// Returns [`FocusEditError`] if `key` is absent from the visible focus session or fails
    /// [`ScopedPinBook::pin`] validation.
    pub fn pin_occurrence(
        &mut self,
        key: &OccurrenceKey,
        at: Vec2,
        scope: PinScope,
        pins: &mut ScopedPinBook,
    ) -> Result<(), FocusEditError> {
        if !self.transient.contains_key(key) {
            return Err(FocusEditError::UnknownOccurrence);
        }
        pins.pin(key, scope, at).map_err(FocusEditError::Pin)?;
        self.sync_effective_pins(pins, Some((key, scope)));
        Ok(())
    }

    pub fn unpin_occurrence(
        &mut self,
        key: &OccurrenceKey,
        scope: PinScope,
        pins: &mut ScopedPinBook,
    ) -> bool {
        let removed = pins.unpin(key, scope);
        if removed {
            self.sync_effective_pins(pins, None);
        }
        removed
    }

    fn sync_effective_pins(
        &mut self,
        pins: &ScopedPinBook,
        just_set: Option<(&OccurrenceKey, PinScope)>,
    ) {
        let keys: Vec<OccurrenceKey> = self.transient.keys().cloned().collect();
        for k in keys {
            if let Some((at, effective_scope)) = pins.effective_pin(&k) {
                self.transient.insert(k.clone(), at);
                self.touches.insert(
                    k,
                    FocusTouch::Pinned {
                        at,
                        scope: effective_scope,
                    },
                );
            } else if just_set.is_none()
                && matches!(self.touches.get(&k), Some(FocusTouch::Pinned { .. }))
                && let Some(&home) = self.pre_focus_home.get(&k)
            {
                self.transient.insert(k.clone(), home);
                self.touches.insert(k, FocusTouch::Untouched);
            }
        }
    }
}

pub fn undo_fold(scene: &mut Scene, fold_undo: &mut Vec<Vec<Fold>>) -> bool {
    let Some(previous) = fold_undo.pop() else {
        return false;
    };
    let old = std::mem::replace(&mut scene.folds, previous);
    if scene.validate_folds().is_err() {
        scene.folds = old;
        return false;
    }
    true
}

#[path = "focus/helpers.rs"]
mod helpers;

use helpers::{
    assign_focus_ring, has_committed_collision, measure_exit_collisions, part_ambient_items,
    resolve_visible_key, select_pulled_candidates, snapshot_uncommitted,
    translate_hidden_fold_members,
};

#[cfg(test)]
#[path = "focus/tests.rs"]
mod tests;
