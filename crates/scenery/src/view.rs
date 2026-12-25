//! A mounted view of one scene. Each call to [`SceneView::present`] works out every item's
//! place once; painting, picking, labels and accessibility then read that frame.

use std::collections::HashMap;

use sceno::{InstanceId, Rect, Size2, Transform2, Vec2};
use scenotime::{BackdropId, FoldId, RegionId, RelationId, Revision, SceneEpoch, SceneTables};
use serde::{Deserialize, Serialize};

use crate::camera::{Camera, CameraLimits, Projector};
use crate::fit::{Extent, FitExtent, FitSettings};
use crate::geometry::{Affine2, ItemGeometry, Outline, Pose, Sizing};
use crate::links::{LinkEnd, LinkGeometry, LinkSettings};
use crate::order::{StackKey, StackRule};
use crate::refs::{FrameId, FrameStamp, ItemRef, Ref, ViewId};

mod build;
mod changes;
mod project;
mod sources;

pub use changes::{ChangeSet, SceneChanges};
pub use sources::{LiftSource, MarkSource, PlainMarks, PositionSource};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewSettings {
    pub stack: StackRule,
    /// How items stand when their mark does not say.
    pub pose: Pose,
    pub limits: CameraLimits,
    pub links: LinkSettings,
    /// Screen distance from its centre within which any item answers a click.
    pub least_reach: f32,
    /// Screen distance within which a link answers a click.
    pub link_reach: f32,
    /// Screen distance within which a fold's badge answers a click.
    pub fold_reach: f32,
    /// Radius of a fold's summary, in world units.
    pub fold_radius: f32,
    /// Room kept around each body when leaving out what is off screen, in world units.
    pub cull_reach: f32,
}

impl Default for ViewSettings {
    fn default() -> Self {
        Self {
            stack: StackRule::Authored,
            pose: Pose::default(),
            limits: CameraLimits::default(),
            links: LinkSettings::default(),
            least_reach: 0.0,
            link_reach: 6.0,
            fold_reach: 12.0,
            fold_radius: 30.0,
            cull_reach: 16.0,
        }
    }
}

/// What a host hands over for one frame.
#[derive(Clone, Copy)]
pub struct ViewInput<'a> {
    pub epoch: SceneEpoch,
    pub revision: Revision,
    pub tables: &'a SceneTables,
    pub marks: &'a dyn MarkSource,
    /// Positions that stand in for the scene's own while something moves.
    pub motion: Option<&'a dyn PositionSource>,
    pub lift: Option<&'a dyn LiftSource>,
    /// What differs from the frame before.
    pub changes: SceneChanges<'a>,
}

impl<'a> ViewInput<'a> {
    /// A still scene with plain marks, taken as new throughout.
    pub fn new(epoch: SceneEpoch, revision: Revision, tables: &'a SceneTables) -> Self {
        Self {
            epoch,
            revision,
            tables,
            marks: &PlainMarks,
            motion: None,
            lift: None,
            changes: SceneChanges::All,
        }
    }
}

/// What a frame could not show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameReport {
    /// Items left out because their transform cannot be undone or is not finite.
    pub unplaced: u32,
    pub shown: u32,
    pub in_view: u32,
}

/// A fold as it is shown: a summary where its members were, or a badge on the member that
/// stands in for them.
#[derive(Clone, Debug, PartialEq)]
pub struct FoldGeometry {
    pub fold: FoldId,
    pub stand_in: Option<InstanceId>,
    pub hidden: u32,
    pub ground: Vec2,
    /// Screen middle of the summary or of the stand-in.
    pub centre: Vec2,
    /// Screen radius of the summary. Zero when a member stands in.
    pub radius: f32,
    /// Where the badge goes on screen.
    pub badge: Vec2,
}

impl FoldGeometry {
    pub fn bounds(&self, badge_reach: f32) -> Rect {
        let (centre, reach) = if self.stand_in.is_some() {
            (self.badge, badge_reach)
        } else {
            (self.centre, self.radius)
        };
        crate::geometry::rect_centred(centre, Size2::new(reach * 2.0, reach * 2.0))
    }
}

/// Something flat on the ground beneath the items.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroundPart {
    Backdrop(BackdropId),
    Region(RegionId),
    /// A relation drawn as a cell of a matrix.
    Cell(RelationId),
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroundShape {
    pub part: GroundPart,
    pub outline: Outline,
    pub to_screen: Affine2,
    pub bounds: Rect,
    /// From the shape's own units to the world.
    placed: Affine2,
}

#[derive(Clone, Debug)]
struct Entry {
    geometry: ItemGeometry,
    /// From the item's own units to the world, before motion.
    placed: Affine2,
    layer: i16,
    order: i32,
    /// Visible and not folded away.
    shown: bool,
    /// The last projection worked.
    usable: bool,
}

/// A relation with its ends found and its lane chosen.
#[derive(Clone, Copy, Debug)]
struct Route {
    relation: RelationId,
    from: LinkEnd,
    to: LinkEnd,
    lane: crate::links::Lane,
    space: Transform2,
}

/// A mounted view.
#[derive(Clone, Debug)]
pub struct SceneView {
    id: ViewId,
    epoch: SceneEpoch,
    revision: Revision,
    frame: FrameId,
    camera: Camera,
    /// The camera of the frame on screen.
    presented: Camera,
    size: Size2,
    settings: ViewSettings,
    entries: Vec<Option<Entry>>,
    /// Shown items, back to front.
    order: Vec<u32>,
    in_view: Vec<u32>,
    fold_of: HashMap<InstanceId, FoldId>,
    folds: Vec<FoldGeometry>,
    fold_members: Vec<Vec<InstanceId>>,
    ground: Vec<GroundShape>,
    routes: Vec<Route>,
    links: Vec<LinkGeometry>,
    spaces: Vec<Option<Transform2>>,
    report: FrameReport,
    declared: Rect,
    /// The next frame has to build every entry again.
    stale: bool,
    /// The shown items changed, so the order has to be listed again.
    unlisted: bool,
}

impl SceneView {
    pub fn new(id: ViewId, size: Size2, settings: ViewSettings) -> Self {
        Self {
            id,
            epoch: SceneEpoch(0),
            revision: Revision(0),
            frame: FrameId(0),
            camera: Camera::default(),
            presented: Camera::default(),
            size,
            settings,
            entries: Vec::new(),
            order: Vec::new(),
            in_view: Vec::new(),
            fold_of: HashMap::new(),
            folds: Vec::new(),
            fold_members: Vec::new(),
            ground: Vec::new(),
            routes: Vec::new(),
            links: Vec::new(),
            spaces: Vec::new(),
            report: FrameReport::default(),
            declared: Rect::default(),
            stale: true,
            unlisted: true,
        }
    }

    pub fn id(&self) -> ViewId {
        self.id
    }

    pub fn camera(&self) -> Camera {
        self.camera
    }

    /// Moves the camera. The frame on screen keeps answering picks until the next one.
    pub fn set_camera(&mut self, camera: Camera) {
        self.camera = camera;
    }

    pub fn size(&self) -> Size2 {
        self.size
    }

    /// Changes the size and keeps the middle of the view where it was.
    pub fn resize(&mut self, size: Size2) {
        self.camera.resize(self.size, size);
        self.size = size;
    }

    pub fn settings(&self) -> &ViewSettings {
        &self.settings
    }

    pub fn set_settings(&mut self, settings: ViewSettings) {
        self.stale |= settings != self.settings;
        self.settings = settings;
    }

    /// The frame that picks are judged against.
    pub fn stamp(&self) -> FrameStamp {
        FrameStamp {
            view: self.id,
            epoch: self.epoch,
            revision: self.revision,
            frame: self.frame,
        }
    }

    pub fn report(&self) -> FrameReport {
        self.report
    }

    /// Works out the frame for this input. The returned stamp names it.
    pub fn present(&mut self, input: &ViewInput<'_>) -> FrameStamp {
        let anew = self.stale || input.epoch != self.epoch || self.frame == FrameId(0);
        self.epoch = input.epoch;
        self.revision = input.revision;
        self.frame.0 += 1;
        self.presented = self.camera;
        self.stale = false;
        self.build(input, anew);
        self.project(input);
        self.stamp()
    }

    /// Where an item is in the frame on screen. `None` when it is hidden, folded or gone.
    pub fn item(&self, instance: InstanceId) -> Option<&ItemGeometry> {
        self.entry(instance)
            .filter(|entry| entry.shown && entry.usable)
            .map(|entry| &entry.geometry)
    }

    fn entry(&self, instance: InstanceId) -> Option<&Entry> {
        self.entries.get(instance.0 as usize)?.as_ref()
    }

    /// Shown items back to front, off screen ones included.
    pub fn items(&self) -> impl DoubleEndedIterator<Item = &ItemGeometry> + ExactSizeIterator {
        self.order.iter().map(|&index| self.geometry_at(index))
    }

    /// Items at least partly on screen, back to front.
    pub fn items_in_view(
        &self,
    ) -> impl DoubleEndedIterator<Item = &ItemGeometry> + ExactSizeIterator {
        self.in_view.iter().map(|&index| self.geometry_at(index))
    }

    fn geometry_at(&self, index: u32) -> &ItemGeometry {
        &self.entries[index as usize]
            .as_ref()
            .expect("the order holds only live entries")
            .geometry
    }

    /// Links at least partly on screen, in scene order.
    pub fn links(&self) -> &[LinkGeometry] {
        &self.links
    }

    pub fn folds(&self) -> &[FoldGeometry] {
        &self.folds
    }

    /// The fold an item is folded into.
    pub fn folded_by(&self, instance: InstanceId) -> Option<FoldId> {
        self.fold_of.get(&instance).copied()
    }

    /// Backdrops, regions and matrix cells, in paint order.
    pub fn ground_shapes(&self) -> &[GroundShape] {
        &self.ground
    }

    pub fn item_ref(&self, instance: InstanceId) -> ItemRef {
        self.reference(instance)
    }

    pub fn reference<T>(&self, id: T) -> Ref<T> {
        Ref {
            view: self.id,
            epoch: self.epoch,
            id,
        }
    }

    /// The instance a reference still names, shown or not. `None` when it belongs to another
    /// view, an earlier epoch or an item since removed.
    pub fn resolve(&self, item: ItemRef) -> Option<InstanceId> {
        (item.view == self.id && item.epoch == self.epoch && self.entry(item.id).is_some())
            .then_some(item.id)
    }

    /// The camera that frames the scene as last presented, or the chosen part of it. `None`
    /// when there is nothing to show.
    pub fn fitted(
        &self,
        settings: &FitSettings,
        only: Option<&dyn Fn(InstanceId) -> bool>,
    ) -> Option<Camera> {
        let mut extent = Extent::new(&self.camera, settings)?;
        let bounds = matches!(
            settings.extent,
            FitExtent::SceneBounds | FitExtent::BoundsAndBodies
        );
        if bounds && only.is_none() && (self.declared.size.w > 0.0 || self.declared.size.h > 0.0) {
            extent.add_ground(self.declared);
        }
        if settings.extent != FitExtent::SceneBounds || only.is_some() {
            let centres = settings.extent == FitExtent::Centres;
            for item in self.items() {
                if only.is_none_or(|chosen| chosen(item.instance)) {
                    self.add_item(&mut extent, item, centres);
                }
            }
            for fold in self.folds.iter().filter(|fold| fold.stand_in.is_none()) {
                if only.is_none() {
                    extent.add_point(fold.ground);
                }
            }
        }
        extent.fit(&self.camera, self.size, settings)
    }

    fn add_item(&self, extent: &mut Extent, item: &ItemGeometry, centre_only: bool) {
        if centre_only {
            extent.add_point(item.ground);
        } else if item.sizing == Sizing::Screen {
            extent.add_fixed(item.ground, item.bounds.size);
        } else if let Some(entry) = self.entry(item.instance) {
            let placed = Affine2 {
                translate: item.ground,
                ..entry.placed
            };
            let level = extent.level();
            let map =
                crate::geometry::screen_map(level, &placed, item.lift, item.stance, item.sizing);
            match item.body.mapped_bounds(&map) {
                Some(bounds) => extent.add_projected(bounds),
                None => extent.add_point(item.ground),
            }
        }
    }

    /// The projection of the frame on screen.
    pub fn projector(&self) -> Option<Projector> {
        self.presented.projector()
    }
}

fn key_for(entry: &Entry, settings: &ViewSettings, projector: &Projector) -> StackKey {
    StackKey::new(
        settings.stack,
        entry.layer,
        entry.order,
        || projector.depth(entry.geometry.ground),
        entry.geometry.instance,
    )
}

#[cfg(test)]
mod tests;
