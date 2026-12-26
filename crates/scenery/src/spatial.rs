//! Scenes that stand on terrain. A [`SpatialRenderer`] draws the ground with cards and lines
//! on it, and says what a point on screen lands on. The renderer belongs to the host; this
//! module gives it the camera, the cards and their order, and turns its hits into the same
//! targets a flat view gives.
//!
//! Elevation is a fact about the scene and view lift is the viewer's own doing. A [`Card`]
//! carries both, apart.

use sceno::{InstanceId, Rect, Vec2};
use scenotime::RelationId;
use serde::{Deserialize, Serialize};

use crate::camera::{Camera, Projector};
use crate::geometry::{Affine2, Outline};
use crate::order::StackKey;
use crate::refs::{FrameStamp, StaleFrame, Target};
use crate::view::SceneView;

mod height_field;
mod heights;

pub use height_field::{Cover, HeightField, HeightPicture};
pub use heights::HeightGrid;

/// What a renderer can do beyond the least asked of it, so that a host can offer only that.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Abilities {
    pub shadows: bool,
    pub transparency: bool,
    pub perspective: bool,
    /// Turning by any angle, and not in quarter turns only.
    pub free_orbit: bool,
}

/// One cell of ground.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Column {
    /// The top of the ground, in scene units.
    pub height: f32,
    pub material: u8,
}

/// Ground in square cells on the scene's plane.
pub trait GroundSource {
    /// The corner of the first cell.
    fn origin(&self) -> Vec2;
    /// The side of a cell.
    fn cell(&self) -> f32;
    /// How many cells across and down.
    fn size(&self) -> (u32, u32);
    /// `None` where there is no ground, or none that may be shown.
    fn column(&self, across: u32, down: u32) -> Option<Column>;
}

/// Where items stand, in scene units above the plane.
pub trait ElevationSource {
    /// `None` when the subject has none. Its card then stands on the ground.
    fn elevation(&self, instance: InstanceId) -> Option<f32>;
}

impl ElevationSource for std::collections::HashMap<InstanceId, f32> {
    fn elevation(&self, instance: InstanceId) -> Option<f32> {
        self.get(&instance).copied()
    }
}

/// No item has an elevation.
#[derive(Clone, Copy, Debug, Default)]
pub struct OnTheGround;

impl ElevationSource for OnTheGround {
    fn elevation(&self, _instance: InstanceId) -> Option<f32> {
        None
    }
}

/// Where a card sits on the point it marks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardFoot {
    /// Its lower edge.
    #[default]
    Edge,
    /// Its middle, which leaves its lower half in the ground.
    Middle,
}

/// An item standing upright in the scene.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub instance: InstanceId,
    /// Position on the plane.
    pub ground: Vec2,
    pub elevation: Option<f32>,
    /// How far the view raises the card, in scene units.
    pub lift: f32,
    pub body: Outline,
    /// From the card's own units to the screen as it would be at an elevation of zero and
    /// with no lift.
    pub to_screen: Affine2,
    /// How far the card's middle is above its foot on screen.
    pub rise: f32,
    pub key: StackKey,
}

/// A straight line between two points in the scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub relation: RelationId,
    pub from: [f32; 3],
    pub to: [f32; 3],
    /// Width on screen.
    pub width: f32,
}

/// The camera of one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpatialView {
    pub stamp: FrameStamp,
    pub camera: Camera,
    pub size: sceno::Size2,
}

/// A point on screen, and how near the viewer it is in scene units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenPoint {
    pub at: Vec2,
    pub near: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpatialHit {
    Card(InstanceId),
    Ground { at: [f32; 3], material: u8 },
}

/// Draws a scene that stands on terrain. Whatever a frame shows at a point is what
/// [`pick`](Self::pick) answers there until the next frame.
pub trait SpatialRenderer {
    /// What a frame is drawn into, such as a texture on the host's device.
    type Picture;
    type Error;

    fn abilities(&self) -> Abilities;

    fn set_ground(&mut self, ground: &dyn GroundSource);

    /// Draws a frame. Cards come back to front.
    ///
    /// # Errors
    ///
    /// Whatever keeps this renderer from drawing. The host then shows the flat view.
    fn frame(
        &mut self,
        view: &SpatialView,
        cards: &[Card],
        lines: &[Line],
    ) -> Result<Self::Picture, Self::Error>;

    /// Where a scene point lands in the last frame, hidden or not.
    fn project(&self, at: [f32; 3]) -> Option<ScreenPoint>;

    fn pick(&self, at: Vec2) -> Option<SpatialHit>;
}

/// The projection of a camera with elevation. Looking straight down, elevation does not show;
/// the lower the camera, the more it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpatialProjector {
    ground: Projector,
    /// Screen units up for each scene unit up, at a zoom of one.
    up: f32,
}

impl SpatialProjector {
    /// `None` when the camera cannot project.
    pub fn new(camera: &Camera) -> Option<Self> {
        let tilt = f64::from(camera.tilt);
        Some(Self {
            ground: camera.projector()?,
            up: (1.0 - tilt * tilt).max(0.0).sqrt() as f32,
        })
    }

    pub fn ground(&self) -> &Projector {
        &self.ground
    }

    /// How far up the screen a scene height reaches.
    pub fn rise(&self, height: f32) -> f32 {
        height * self.up * self.ground.zoom()
    }

    pub fn project(&self, [x, y, height]: [f32; 3]) -> ScreenPoint {
        let foot = self.ground.ground(Vec2::new(x, y));
        let level = self.ground.turned_down(Vec2::new(x, y));
        ScreenPoint {
            at: Vec2::new(foot.x, foot.y - self.rise(height)),
            near: level * self.up + height * self.ground.camera().tilt,
        }
    }

    /// The scene point under a screen point at a given nearness.
    pub fn point_at(&self, screen: Vec2, near: f32) -> [f32; 3] {
        let camera = self.ground.camera();
        let down = (screen.y - camera.offset.y) / camera.zoom;
        let level = down * camera.tilt + near * self.up;
        let height = near * camera.tilt - down * self.up;
        let foot = Vec2::new(
            screen.x,
            camera.offset.y + level * camera.tilt * camera.zoom,
        );
        let at = self.ground.to_world(foot);
        [at.x, at.y, height]
    }
}

impl Card {
    /// The card's map to the screen once its elevation is known. `ground` is the height of
    /// the terrain under it.
    pub fn placed(&self, projector: &SpatialProjector, ground: f32) -> Affine2 {
        let up = projector.rise(self.elevation.unwrap_or(ground))
            + self.lift * projector.ground().zoom()
            + self.rise;
        let mut placed = self.to_screen;
        placed.translate.y -= up;
        placed
    }

    /// The point in the scene that the card marks. Lift is no part of it.
    pub fn foot(&self, ground: f32) -> [f32; 3] {
        [
            self.ground.x,
            self.ground.y,
            self.elevation.unwrap_or(ground),
        ]
    }

    pub fn bounds(&self, projector: &SpatialProjector, ground: f32) -> Option<Rect> {
        self.body.mapped_bounds(&self.placed(projector, ground))
    }
}

impl SceneView {
    /// The camera of the frame on screen, for a renderer.
    pub fn spatial(&self) -> SpatialView {
        SpatialView {
            stamp: self.stamp(),
            camera: self
                .projector()
                .map_or_else(|| self.camera(), |projector| projector.camera()),
            size: self.size(),
        }
    }

    /// Every shown item as an upright card, back to front.
    pub fn cards(&self, elevation: &dyn ElevationSource, foot: CardFoot) -> Vec<Card> {
        let Some(projector) = self.projector() else {
            return Vec::new();
        };
        let mut cards: Vec<Card> = self
            .items()
            .filter_map(|item| {
                let to_screen = self.upright(item.instance, &projector)?;
                let bounds = item.body.mapped_bounds(&to_screen)?;
                let rise = match foot {
                    CardFoot::Middle => 0.0,
                    CardFoot::Edge => bounds.origin.y + bounds.size.h - to_screen.translate.y,
                };
                Some(Card {
                    instance: item.instance,
                    ground: item.ground,
                    elevation: elevation.elevation(item.instance),
                    lift: item.lift,
                    body: item.body.clone(),
                    to_screen,
                    rise,
                    key: StackKey {
                        depth: projector.depth(item.ground),
                        ..item.key
                    },
                })
            })
            .collect();
        cards.sort_by_key(|card| card.key);
        cards
    }

    /// What a point lands on in a spatial frame: the card or ground the renderer shows there.
    ///
    /// # Errors
    ///
    /// [`StaleFrame`] when the renderer's frame, or the point's, is not the one on screen.
    pub fn pick_spatial<R: SpatialRenderer>(
        &self,
        stamp: FrameStamp,
        at: Vec2,
        renderer: &R,
    ) -> Result<Option<Target>, StaleFrame> {
        if stamp != self.stamp() {
            return Err(StaleFrame {
                given: stamp,
                current: self.stamp(),
            });
        }
        Ok(renderer.pick(at).map(|hit| match hit {
            SpatialHit::Card(instance) => Target::Item(self.reference(instance)),
            SpatialHit::Ground { at: [x, y, _], .. } => Target::Ground(Vec2::new(x, y)),
        }))
    }
}

#[cfg(test)]
mod tests;
