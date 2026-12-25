//! Names for what is on screen, good for one mounted view and one scene epoch.

use std::sync::atomic::{AtomicU64, Ordering};

use sceno::{InstanceId, Vec2};
use scenotime::{FoldId, RegionId, RelationId, Revision, SceneEpoch};

/// One mount of a view, from when it is opened until it is closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ViewId(pub u64);

impl ViewId {
    /// A name no other view in this process has had.
    pub fn mint() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FrameId(pub u64);

/// The frame an event is judged against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameStamp {
    pub view: ViewId,
    pub epoch: SceneEpoch,
    pub revision: Revision,
    pub frame: FrameId,
}

/// A reference to one thing in one view of one scene epoch. It never comes to mean
/// something else: once its view, epoch or thing is gone it names nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ref<T> {
    pub view: ViewId,
    pub epoch: SceneEpoch,
    pub id: T,
}

pub type ItemRef = Ref<InstanceId>;
pub type LinkRef = Ref<RelationId>;
pub type FoldRef = Ref<FoldId>;
pub type RegionRef = Ref<RegionId>;

/// What a point on screen lands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    Item(ItemRef),
    Link(LinkRef),
    Fold(FoldRef),
    Region(RegionRef),
    /// Empty ground, at this world point.
    Ground(Vec2),
}

impl Target {
    pub fn item(&self) -> Option<ItemRef> {
        match self {
            Self::Item(item) => Some(*item),
            _ => None,
        }
    }

    pub fn is_ground(&self) -> bool {
        matches!(self, Self::Ground(_))
    }

    /// A key for an accessibility tree, distinct for every item, link, fold and region of a
    /// scene. `None` for empty ground.
    pub fn access_key(&self) -> Option<u64> {
        let (kind, id) = match self {
            Self::Item(item) => (0_u64, item.id.0),
            Self::Link(link) => (1, link.id.0),
            Self::Fold(fold) => (2, fold.id.0),
            Self::Region(region) => (3, region.id.0),
            Self::Ground(_) => return None,
        };
        Some(kind << 32 | u64::from(id))
    }
}

/// A pointer event that belongs to a frame no longer on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaleFrame {
    pub given: FrameStamp,
    pub current: FrameStamp,
}

impl std::fmt::Display for StaleFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the input belongs to frame {} of view {}, and frame {} of view {} is on screen",
            self.given.frame.0, self.given.view.0, self.current.frame.0, self.current.view.0
        )
    }
}

impl std::error::Error for StaleFrame {}
