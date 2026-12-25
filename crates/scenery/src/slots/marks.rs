use sceno::{InstanceId, ProjectedItem, RoutedRelation};
use scenograph::presentation::Body;
use scenotime::{RelationId, SceneEpoch};

use super::Slots;
use crate::geometry::Pose;
use crate::refs::ViewId;
use crate::view::{MarkSource, ViewSettings};

/// A host's marks, with measured items at the size their content reported.
pub struct MeasuredMarks<'a, C> {
    pub marks: &'a dyn MarkSource,
    pub slots: &'a Slots<C>,
    pub settings: ViewSettings,
    /// The mount and epoch about to be presented. Sizes measured for another are left out.
    pub view: ViewId,
    pub epoch: SceneEpoch,
}

impl<C> MarkSource for MeasuredMarks<'_, C> {
    fn body(&self, instance: InstanceId, item: &ProjectedItem) -> Body {
        self.marks.body(instance, item)
    }

    fn pose(&self, instance: InstanceId, item: &ProjectedItem) -> Option<Pose> {
        let pose = self.marks.pose(instance, item);
        match self.slots.measured(self.view, self.epoch, instance) {
            Some(size) => Some(Pose {
                size: Some(size),
                ..pose.unwrap_or(self.settings.pose)
            }),
            None => pose,
        }
    }

    fn shows_link(&self, relation: RelationId, link: &RoutedRelation) -> bool {
        self.marks.shows_link(relation, link)
    }
}
