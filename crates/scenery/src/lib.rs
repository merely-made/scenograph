#![doc = include_str!("../README.md")]

pub mod camera;
pub mod carry;
pub mod choice;
pub mod cull;
pub mod fit;
#[cfg(feature = "focus")]
pub mod focus;
pub mod geometry;
pub mod gesture;
pub mod hit;
pub mod labels;
pub mod links;
pub mod order;
#[cfg(feature = "paint")]
pub mod paint;
pub mod refs;
pub mod slots;
#[cfg(feature = "spatial")]
pub mod spatial;
pub mod unit;
pub mod view;

#[cfg(test)]
mod test_scenes;

pub use camera::{Camera, CameraLimits, Glide, GlideSettings, Projector, SavedView};
pub use fit::{Align, Extent, FitExtent, FitSettings, InsetSpace, Insets, fit_points, fit_rect};
#[cfg(feature = "focus")]
pub use focus::{
    EncodedAxes, FocusCandidate, FocusEditError, FocusExitMotion, FocusExitOutcome, FocusPull,
    FocusReason, FocusSession, FocusTouch, undo_fold,
};
pub use geometry::{Affine2, ItemGeometry, Outline, Pose, Sizing, Stance};
pub use gesture::{
    Binding, Button, ChildEvent, GestureSettings, Gestures, Handled, Input, Key, Modifiers, Phase,
    PointerKind, SelectMode, ViewRequest,
};
pub use hit::{Direction, HitKind, SemanticItem, Within};
pub use order::{StackKey, StackRule};
pub use refs::{
    FoldRef, FrameId, FrameStamp, ItemRef, LinkRef, Ref, RegionRef, StaleFrame, Target, ViewId,
};
pub use slots::{
    BindingGeneration, MeasuredMarks, NoSlots, Refusal, Route, Slot, SlotAnswer, SlotAsk,
    SlotChanges, SlotHost, SlotRef, SlotRoutes, SlotSettings, SlotSizing, SlotWish, Slots,
};
pub use view::{
    ChangeSet, LiftSource, MarkSource, PlainMarks, PositionSource, SceneChanges, SceneView,
    ViewInput, ViewSettings,
};
