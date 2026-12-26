//! Reading where bodies are.

use std::collections::HashMap;

use scenery::PositionSource;
use sceno::{InstanceId, Vec2};
use scenotime::SceneEpoch;

use crate::bodies::BodyId;
use crate::shifter::Shifter;

/// Where every item was at one moment. It is good only for the binding it was taken under.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub epoch: SceneEpoch,
    pub binding: u64,
    pub positions: HashMap<InstanceId, Vec2>,
}

impl PositionSource for Sample {
    fn position(&self, instance: InstanceId) -> Option<Vec2> {
        self.positions.get(&instance).copied()
    }
}

impl Shifter {
    /// A body's place now, in world units.
    pub fn body_position(&self, body: BodyId) -> Option<Vec2> {
        if let Some(grab) = self.grab.filter(|grab| grab.body == body) {
            return Some(grab.at);
        }
        let held = self.bodies.get(body)?;
        Some(
            self.layout
                .position_of(held.key)
                .map_or(held.home, |at| Vec2::new(at.x, at.y)),
        )
    }

    /// Takes every item's place, for use somewhere else or later.
    pub fn sample(&self) -> Sample {
        let own = self.bodies.iter().filter_map(|(id, _)| match id {
            BodyId::Item(instance) => Some(instance),
            BodyId::Fold(_) => None,
        });
        Sample {
            epoch: self.epoch(),
            binding: self.binding(),
            positions: own
                .chain(self.bodies.riders())
                .filter_map(|instance| Some((instance, self.position(instance)?)))
                .collect(),
        }
    }

    /// Returns the sample if it still describes these bodies. One taken before the scene was
    /// bound again, or before a body was removed, is gone.
    pub fn accept(&self, sample: Sample) -> Option<Sample> {
        (sample.epoch == self.epoch() && sample.binding == self.binding()).then_some(sample)
    }
}

/// A shifter can be read directly, without taking a sample first.
impl PositionSource for Shifter {
    fn position(&self, instance: InstanceId) -> Option<Vec2> {
        let (body, offset) = self.bodies.carrier(instance)?;
        let at = self.body_position(body)?;
        Some(Vec2::new(at.x + offset.x, at.y + offset.y))
    }
}
