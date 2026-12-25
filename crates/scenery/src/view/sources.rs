use std::collections::HashMap;

use sceno::{InstanceId, ProjectedItem, RoutedRelation, Vec2};
use scenograph::presentation::{Body, NodeMark};
use scenotime::RelationId;

use crate::geometry::Pose;

/// How each occurrence is drawn. Two occurrences of one source may differ.
pub trait MarkSource {
    /// The body an item wears. `Body::None` uses the footprint's own outline.
    fn body(&self, _instance: InstanceId, _item: &ProjectedItem) -> Body {
        Body::None
    }

    /// How the item stands. `None` uses the view's setting.
    fn pose(&self, _instance: InstanceId, _item: &ProjectedItem) -> Option<Pose> {
        None
    }

    /// Whether a link is drawn and can be clicked.
    fn shows_link(&self, _relation: RelationId, _link: &RoutedRelation) -> bool {
        true
    }
}

/// Every item as its footprint says.
#[derive(Clone, Copy, Debug, Default)]
pub struct PlainMarks;

impl MarkSource for PlainMarks {}

impl MarkSource for HashMap<InstanceId, NodeMark> {
    fn body(&self, instance: InstanceId, _item: &ProjectedItem) -> Body {
        self.get(&instance).map_or(Body::None, |mark| mark.body)
    }
}

/// Where moving items are now, in world units.
pub trait PositionSource {
    /// `None` leaves the item where the scene has it.
    fn position(&self, instance: InstanceId) -> Option<Vec2>;
}

impl PositionSource for HashMap<InstanceId, Vec2> {
    fn position(&self, instance: InstanceId) -> Option<Vec2> {
        self.get(&instance).copied()
    }
}

/// How far the view raises an item off the ground, in world units. A raised item keeps its
/// ground point, and the scene's own elevation is a separate matter.
pub trait LiftSource {
    fn lift(&self, instance: InstanceId) -> f32;
}

impl LiftSource for HashMap<InstanceId, f32> {
    fn lift(&self, instance: InstanceId) -> f32 {
        self.get(&instance).copied().unwrap_or(0.0)
    }
}
