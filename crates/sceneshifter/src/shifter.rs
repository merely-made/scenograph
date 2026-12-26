use scenery::view::ChangeSet;
use sceno::Vec2;
use scenotime::{SceneEpoch, SceneTables};
use seiche::catalog::LawInputs;
use seiche::{
    AnchorSpring, Axes, ForceSetDescriptor, LawInputsData, LayoutView, NodeKey, Physics, Role,
};
use serde::{Deserialize, Serialize};

use crate::bodies::{Bodies, BodyId, BodySource, Keys, Turnover};
use crate::drag::{Grab, on_axes, point};
use crate::rest::{Rest, RestSettings};
use crate::roles::Roles;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShifterSettings {
    /// How many steps a change gets to settle in.
    pub settle_ticks: u32,
    /// How hard an anchored body is pulled home while the simulation runs.
    pub anchor_stiffness: f32,
    /// How near two bodies may come when both axes encode data and only contact is left.
    pub contact: f32,
    pub rest: RestSettings,
}

impl Default for ShifterSettings {
    fn default() -> Self {
        Self {
            settle_ticks: 360,
            anchor_stiffness: seiche::DEFAULT_ANCHOR_STIFFNESS / 24.0,
            contact: 2.0 * seiche::NODE_BODY_RADIUS,
            rest: RestSettings::default(),
        }
    }
}

/// Moves the items of one scene with a Seiche simulation. The scene is never written to:
/// where the bodies are is an overlay that a view reads as its `motion`, and a view that
/// stops reading it shows the solved positions again.
pub struct Shifter {
    pub(crate) physics: Physics,
    pub(crate) layout: LayoutView,
    pub(crate) bodies: Bodies,
    pub(crate) roles: Roles,
    pub(crate) encoded: Axes,
    pub(crate) grab: Option<Grab>,
    pub(crate) paused: bool,
    /// The simulation was last started under a law that never rests.
    restless: bool,
    settings: ShifterSettings,
    forces: Option<ForceSetDescriptor>,
    rest: Rest,
    epoch: SceneEpoch,
    binding: u64,
    revision: u64,
}

impl std::fmt::Debug for Shifter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Shifter")
            .field("bodies", &self.bodies.len())
            .field("epoch", &self.epoch)
            .field("binding", &self.binding)
            .field("paused", &self.paused)
            .field("grab", &self.grab)
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "engine")]
impl Default for Shifter {
    /// A simulation in this process, stepped by [`Shifter::advance`].
    fn default() -> Self {
        Self::new(
            Physics::inline(seiche::Simulation::new(), 0),
            Keys::Assigned,
            ShifterSettings::default(),
        )
    }
}

impl Shifter {
    pub fn new(physics: Physics, keys: Keys, settings: ShifterSettings) -> Self {
        Self {
            physics,
            layout: LayoutView::new(),
            bodies: Bodies::new(keys),
            roles: Roles::default(),
            encoded: Axes::NONE,
            grab: None,
            paused: false,
            restless: false,
            settings,
            forces: None,
            rest: Rest::new(settings.rest),
            epoch: SceneEpoch(0),
            binding: 0,
            revision: 0,
        }
    }

    pub fn bodies(&self) -> &Bodies {
        &self.bodies
    }

    pub fn epoch(&self) -> SceneEpoch {
        self.epoch
    }

    /// Advances whenever the bodies are bound again or one of them goes.
    pub fn binding(&self) -> u64 {
        self.binding
    }

    /// Advances whenever a position may have changed.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The simulation itself, for speed, devices, fields and measurements.
    pub fn physics(&self) -> &Physics {
        &self.physics
    }

    pub fn physics_mut(&mut self) -> &mut Physics {
        &mut self.physics
    }

    pub fn settings(&self) -> &ShifterSettings {
        &self.settings
    }

    pub fn set_settings(&mut self, settings: ShifterSettings) {
        self.settings = settings;
        self.rest.settings = settings.rest;
        self.apply_roles();
        self.apply_forces();
        self.wake();
    }

    /// Takes a scene as new. Every body starts again, a held one is let go and earlier samples
    /// no longer count.
    pub fn bind(&mut self, epoch: SceneEpoch, tables: &SceneTables, source: &dyn BodySource) {
        self.let_go();
        let retired = self.bodies.clear();
        self.rest.retain(|_| false);
        self.epoch = epoch;
        self.binding += 1;
        self.read(tables, source, retired);
    }

    /// Follows changes inside one epoch. Bodies that remain keep their places.
    pub fn patch(&mut self, tables: &SceneTables, changes: &ChangeSet, source: &dyn BodySource) {
        if !changes.items.is_empty() || changes.links || changes.structure {
            self.read(tables, source, Vec::new());
        }
    }

    fn read(&mut self, tables: &SceneTables, source: &dyn BodySource, mut retired: Vec<NodeKey>) {
        let Turnover {
            fresh,
            retired: gone,
            rehomed,
        } = self.bodies.read(tables, source);
        if !gone.is_empty() {
            self.binding += 1;
        }
        self.rest.retain(|key| !gone.contains(key));
        retired.extend(gone);
        if self
            .grab
            .is_some_and(|grab| self.bodies.get(grab.body).is_none())
        {
            self.let_go();
        }
        let starts: std::collections::HashMap<BodyId, Vec2> = fresh
            .into_iter()
            .filter_map(|id| Some((id, source.start(id).or(Some(self.bodies.get(id)?.home))?)))
            .collect();
        let nodes = self
            .bodies
            .iter()
            .map(|(id, body)| (body.key, point(*starts.get(&id).unwrap_or(&body.home))))
            .collect();
        self.physics.sync_nodes_retiring(nodes, retired);
        self.physics.sync_edges(self.bodies.links().to_vec());
        for (id, at) in &starts {
            if let Some(key) = self.bodies.key(*id) {
                self.layout.set_position(key, point(*at));
            }
        }
        if self.encoded.any() {
            self.follow_encoded(&rehomed);
        }
        self.apply_roles();
        self.apply_forces();
        self.wake();
        self.physics.refresh(&mut self.layout);
    }

    /// Moves bodies whose encoded value changed to the new value, and leaves the free axis.
    fn follow_encoded(&mut self, rehomed: &[BodyId]) {
        let held = self.grab.map(|grab| grab.body);
        let moved = rehomed
            .iter()
            .filter(|id| held != Some(**id))
            .filter_map(|&id| {
                let body = self.bodies.get(id)?;
                Some((
                    body.key,
                    on_axes(body, self.body_position(id)?, self.encoded),
                ))
            })
            .collect();
        self.place(moved);
    }

    pub fn roles(&self) -> &Roles {
        &self.roles
    }

    pub fn set_roles(&mut self, roles: Roles) {
        self.roles = roles;
        self.apply_roles();
        self.wake();
    }

    pub fn role(&self, body: BodyId) -> Option<Role> {
        Some(self.roles.role(body, self.bodies.get(body)?))
    }

    /// The axes that carry data. A body only ever leaves its value on them while held.
    pub fn encoded_axes(&self) -> Axes {
        self.encoded
    }

    pub fn set_encoded_axes(&mut self, axes: Axes) {
        self.encoded = axes;
        self.apply_roles();
        self.apply_forces();
        self.wake();
    }

    /// Sets the law. The nodes, links and groups it works on are filled in from the bodies,
    /// now and whenever they change. `None` leaves the simulation's own forces in place.
    pub fn set_forces(&mut self, forces: Option<ForceSetDescriptor>) {
        if forces == self.forces {
            return;
        }
        self.forces = forces;
        self.apply_forces();
        self.wake();
    }

    pub fn forces(&self) -> Option<&ForceSetDescriptor> {
        self.forces.as_ref()
    }

    /// Steps the simulation once for a frame. Returns whether another frame is needed.
    pub fn advance(&mut self) -> bool {
        if self.paused {
            if !self.physics.runs_inline() {
                self.physics.refresh(&mut self.layout);
            }
            return false;
        }
        let was_settling = self.physics.is_settling();
        let settling = self.physics.advance_frame(&mut self.layout);
        let budget_ended = self.rest.budget_ended(self.physics.is_settling());
        if self.grab.is_some() {
            self.rest.arm();
        } else if self.rest.rested(self.physics.rms_speed()) || budget_ended {
            self.start_home();
        }
        self.rest.step(&mut self.physics);
        let moving = settling || self.rest.gliding();
        if moving || was_settling {
            self.touch();
        }
        moving
    }

    fn start_home(&mut self) {
        let glide: Vec<_> = self
            .bodies
            .iter()
            .filter(|&(id, body)| self.roles.role(id, body) == Role::Anchored)
            .filter_map(|(_, body)| {
                let at = self.layout.position_of(body.key)?;
                Some((body.key, at, point(body.home)))
            })
            .collect();
        self.rest.start(&mut self.physics, glide);
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn is_settling(&self) -> bool {
        !self.paused && (self.physics.is_settling() || self.rest.gliding())
    }

    /// Stops all motion. A held body is let go, seeded bodies stay where they are, and
    /// anchored and pinned ones are home at once. Bodies can still be moved by hand.
    pub fn pause(&mut self) {
        if self.paused {
            return;
        }
        if let Some(grab) = self.grab {
            self.let_go();
            if let Some(body) = self.bodies.get(grab.body) {
                let at = on_axes(body, grab.at, self.encoded);
                self.place(vec![(body.key, at)]);
            }
        }
        self.release_parked();
        self.paused = true;
        self.land();
        self.physics.halt();
    }

    pub fn resume(&mut self) {
        if std::mem::take(&mut self.paused) {
            if let Some((key, grab)) = self
                .grab
                .and_then(|grab| Some((self.bodies.key(grab.body)?, grab)))
            {
                self.physics.pin(key, point(grab.at));
                self.physics.set_dragging(true);
            }
            self.apply_roles();
            self.wake();
        }
    }

    /// Puts every body back where the scene has it.
    pub fn restore(&mut self) {
        self.let_go();
        self.release_parked();
        let homes = self.bodies.iter().map(|(_, body)| (body.key, body.home));
        self.place(homes.collect());
        self.apply_roles();
        self.wake();
    }

    /// Puts anchored and pinned bodies home without a glide.
    fn land(&mut self) {
        let homes = self
            .bodies
            .iter()
            .filter(|&(id, body)| {
                self.grab.is_none_or(|grab| grab.body != id)
                    && self.roles.role(id, body) != Role::Seeded
                    && self.body_position(id) != Some(body.home)
            })
            .map(|(_, body)| (body.key, body.home));
        self.place(homes.collect());
    }

    /// Lets go of a held body and leaves it where the simulation has it.
    fn let_go(&mut self) {
        if let Some(grab) = self.grab.take() {
            if let Some(key) = self.bodies.key(grab.body) {
                self.physics.unpin(key);
            }
            self.physics.set_dragging(false);
            self.touch();
        }
    }

    pub(crate) fn place(&mut self, places: Vec<(NodeKey, Vec2)>) {
        if places.is_empty() {
            return;
        }
        for &(key, at) in &places {
            self.layout.set_position(key, point(at));
        }
        let places = places.into_iter().map(|(key, at)| (key, point(at)));
        self.physics.seed(places.collect());
        self.touch();
    }

    pub(crate) fn apply_roles(&mut self) {
        let mut anchors = Vec::new();
        let mut locks = Vec::new();
        // With both axes encoded, contact alone moves bodies and has to be free to.
        let locked = if self.encoded == Axes::BOTH {
            Axes::NONE
        } else {
            self.encoded
        };
        for (id, body) in self.bodies.iter() {
            if self.grab.is_some_and(|grab| grab.body == id) {
                continue;
            }
            match self.roles.role(id, body) {
                Role::Seeded => self.physics.unpin(body.key),
                Role::Anchored => {
                    self.physics.unpin(body.key);
                    anchors.push((body.key, (body.home.x, body.home.y)));
                },
                Role::Pinned => self.physics.pin(body.key, point(body.home)),
            }
            locks.push((body.key, locked));
        }
        self.physics.set_axis_locks(locks);
        let stiffness = self.settings.anchor_stiffness.max(0.0);
        let pull = (stiffness > 0.0 && !anchors.is_empty())
            .then(|| AnchorSpring::new(anchors).with_stiffness(stiffness));
        self.physics.set_anchor_force(pull);
        if self.paused {
            self.land();
        }
    }

    pub(crate) fn apply_forces(&mut self) {
        if self.encoded == Axes::BOTH {
            self.physics.set_force_set(ForceSetDescriptor {
                law: seiche::PhysicsLaw::Springs,
                composition: None,
                overlays: Vec::new(),
                sources: seiche::catalog::LawSources::bare(),
                inputs: LawInputsData::default(),
                contact_cutoff: Some(self.settings.contact),
            });
            return;
        }
        let Some(forces) = &self.forces else { return };
        let nodes = self.bodies.iter().map(|(_, body)| body.key).collect();
        let groups = self
            .bodies
            .iter()
            .filter_map(|(_, body)| Some((body.key, body.group.clone()?)))
            .collect();
        let inputs = LawInputs::from_parts(nodes, self.bodies.links().to_vec(), groups);
        self.physics.set_force_set(ForceSetDescriptor {
            contact_cutoff: forces.contact_cutoff,
            ..inputs.describe(
                forces.law,
                forces.composition.as_ref(),
                &forces.overlays,
                forces.sources,
            )
        });
    }

    pub(crate) fn release_parked(&mut self) {
        let pinned: std::collections::HashSet<NodeKey> = self
            .bodies
            .iter()
            .filter(|&(id, body)| self.roles.role(id, body) == Role::Pinned)
            .map(|(_, body)| body.key)
            .collect();
        self.rest
            .release(&mut self.physics, |key| pinned.contains(&key));
    }

    /// Lets the simulation run again after a change, unless it is paused.
    pub(crate) fn wake(&mut self) {
        self.touch();
        if self.paused {
            return;
        }
        self.release_parked();
        let restless = self.forces.as_ref().is_some_and(never_rests);
        if std::mem::replace(&mut self.restless, restless) && !restless {
            // Seiche keeps the longer of two runs, so an endless one has to be ended first.
            self.physics.halt();
            self.physics.set_dragging(self.grab.is_some());
        }
        self.physics.settle(if restless {
            u32::MAX
        } else {
            self.settings.settle_ticks
        });
    }

    pub(crate) fn touch(&mut self) {
        self.revision += 1;
    }

    /// Bodies held at home after coming to rest.
    pub fn parked_count(&self) -> usize {
        self.rest.parked_count()
    }
}

fn never_rests(forces: &ForceSetDescriptor) -> bool {
    let laws = forces
        .composition
        .as_ref()
        .map_or_else(|| vec![forces.law], seiche::PhysicsComposition::laws);
    laws.iter().any(|law| law.never_rests())
        || forces.overlays.iter().any(|overlay| overlay.never_rests())
}
