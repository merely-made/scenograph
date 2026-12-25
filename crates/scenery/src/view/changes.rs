use sceno::InstanceId;
use scenotime::{SceneDiff, SceneOp};

/// What a host changed since the frame before.
#[derive(Clone, Copy, Debug, Default)]
pub enum SceneChanges<'a> {
    /// Take everything as new.
    #[default]
    All,
    /// The scene and marks are as they were. The camera, motion and lift may still differ.
    Nothing,
    Some(&'a ChangeSet),
}

/// The parts of a scene that changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangeSet {
    /// Items added, changed, removed, or given another mark.
    pub items: Vec<InstanceId>,
    /// Links added, changed, removed, shown or hidden.
    pub links: bool,
    /// Regions, backdrops or the scene's bounds changed.
    pub ground: bool,
    /// Spaces or folds changed, which can move or hide anything.
    pub structure: bool,
}

impl ChangeSet {
    /// Reads the changes off a scene diff.
    pub fn of(diff: &SceneDiff) -> Self {
        let mut out = Self::default();
        for operation in &diff.operations {
            out.add(operation);
        }
        out
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && !self.links && !self.ground && !self.structure
    }

    pub fn add(&mut self, operation: &SceneOp) {
        match operation {
            SceneOp::AddItem { index, .. }
            | SceneOp::UpdateItem { index, .. }
            | SceneOp::TombstoneItem { index }
            | SceneOp::SetItemLayer { index, .. }
            | SceneOp::SetItemOrder { index, .. } => self.items.push(*index),
            SceneOp::AddRelation { .. }
            | SceneOp::UpdateRelation { .. }
            | SceneOp::TombstoneRelation { .. } => self.links = true,
            SceneOp::AddRegion { .. }
            | SceneOp::UpdateRegion { .. }
            | SceneOp::TombstoneRegion { .. }
            | SceneOp::AddBackdrop { .. }
            | SceneOp::UpdateBackdrop { .. }
            | SceneOp::TombstoneBackdrop { .. }
            | SceneOp::SetBounds { .. } => self.ground = true,
            SceneOp::AddSpace { .. }
            | SceneOp::UpdateSpace { .. }
            | SceneOp::TombstoneSpace { .. }
            | SceneOp::AddFold { .. }
            | SceneOp::UpdateFold { .. }
            | SceneOp::SetFoldStandIn { .. }
            | SceneOp::TombstoneFold { .. } => self.structure = true,
            SceneOp::AddSource { .. }
            | SceneOp::UpdateSource { .. }
            | SceneOp::TombstoneSource { .. }
            | SceneOp::SetRelationConstraints { .. }
            | SceneOp::SetFrame { .. }
            | SceneOp::SetGeneration { .. } => {},
        }
    }
}
