//! Bringing anchored bodies home once a simulation comes to rest.

use std::collections::HashSet;

use euclid::default::Point2D;
use seiche::{NodeKey, Physics};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RestSettings {
    /// The root mean square speed below which a simulation counts as at rest.
    pub speed_floor: f32,
    /// How many frames the way home takes.
    pub home_frames: u32,
}

impl Default for RestSettings {
    fn default() -> Self {
        Self {
            speed_floor: 1.0,
            home_frames: 18,
        }
    }
}

/// Watches for rest, then glides bodies to their homes and holds them there.
#[derive(Clone, Debug, Default)]
pub struct Rest {
    pub settings: RestSettings,
    armed: bool,
    glide: Vec<(NodeKey, Point2D<f32>, Point2D<f32>)>,
    frame: u32,
    parked: HashSet<NodeKey>,
    stepping: bool,
}

impl Rest {
    pub fn new(settings: RestSettings) -> Self {
        Self {
            settings,
            ..Self::default()
        }
    }

    /// Forgets the bodies that are gone.
    pub fn retain(&mut self, keep: impl Fn(&NodeKey) -> bool) {
        self.glide.retain(|(key, _, _)| keep(key));
        self.parked.retain(keep);
    }

    /// Whether the simulation stopped stepping since the last call.
    pub fn budget_ended(&mut self, stepping: bool) -> bool {
        let ended = self.stepping && !stepping;
        self.stepping = stepping;
        ended
    }

    /// Whether the simulation came to rest since the last call that saw it move.
    pub fn rested(&mut self, speed: f32) -> bool {
        if speed >= self.settings.speed_floor {
            self.armed = true;
            return false;
        }
        std::mem::take(&mut self.armed)
    }

    /// Makes the next slow moment count as coming to rest.
    pub fn arm(&mut self) {
        self.armed = true;
    }

    /// Bodies on their way home or held there.
    pub fn held(&self) -> Vec<NodeKey> {
        let gliding = self.glide.iter().map(|(key, _, _)| *key);
        gliding.chain(self.parked.iter().copied()).collect()
    }

    pub fn parked_count(&self) -> usize {
        self.parked.len()
    }

    pub fn gliding(&self) -> bool {
        !self.glide.is_empty()
    }

    /// Sends bodies from where they are to their homes.
    pub fn start(
        &mut self,
        physics: &mut Physics,
        glide: impl IntoIterator<Item = (NodeKey, Point2D<f32>, Point2D<f32>)>,
    ) {
        self.glide = glide
            .into_iter()
            .filter(|(key, at, home)| at != home && !self.parked.contains(key))
            .collect();
        self.frame = 0;
        if self.gliding() && !physics.is_settling() {
            physics.settle(self.settings.home_frames + 2);
        }
    }

    pub fn step(&mut self, physics: &mut Physics) {
        if !self.gliding() {
            return;
        }
        self.frame += 1;
        if self.frame > self.settings.home_frames {
            self.parked
                .extend(self.glide.drain(..).map(|(key, _, _)| key));
            return;
        }
        let t = self.frame as f32 / self.settings.home_frames as f32;
        let eased = t * t * (3.0 - 2.0 * t);
        for &(key, from, to) in &self.glide {
            physics.pin(key, from.lerp(to, eased));
        }
    }

    /// Lets go of everything held, apart from what `keep` names.
    pub fn release(&mut self, physics: &mut Physics, keep: impl Fn(NodeKey) -> bool) {
        let gliding = self.glide.drain(..).map(|(key, _, _)| key);
        for key in gliding.chain(self.parked.drain()) {
            if !keep(key) {
                physics.unpin(key);
            }
        }
    }
}
