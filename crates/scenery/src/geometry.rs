//! One projected record for each item. Paint, picking, link ends, label room and the bounds
//! a screen reader is given all read it, so none of them works a position out again.

use sceno::{InstanceId, Rect, Size2, Transform2, Vec2};
use serde::{Deserialize, Serialize};

use crate::camera::Projector;
use crate::order::StackKey;

mod affine;
mod outline;
mod rect;

pub use affine::Affine2;
pub use outline::Outline;
pub use rect::{
    centre_of, far_corner, grown, length_of, rect_between, rect_centred, rect_contains,
    rect_is_finite, rects_meet,
};

/// Whether an item lies on the ground plane or stands facing the viewer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stance {
    #[default]
    Ground,
    Upright,
}

/// Whether an item's size follows the zoom or stays fixed on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sizing {
    #[default]
    World,
    Screen,
}

/// How an item stands in the view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pose {
    pub stance: Stance,
    pub sizing: Sizing,
    /// Corner radius of a rounded body, in the item's units.
    pub corner: f32,
    /// A size to paint and click in place of the footprint's own, which a point needs.
    pub size: Option<Size2>,
}

/// Where one item is in a frame.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemGeometry {
    pub instance: InstanceId,
    /// Position on the ground in world units, after any motion.
    pub ground: Vec2,
    /// How far the view raises the item above its ground point, in world units. This is
    /// the viewer's lift and says nothing about the scene's elevation.
    pub lift: f32,
    /// From the item's own units to the screen.
    pub to_screen: Affine2,
    pub stance: Stance,
    pub sizing: Sizing,
    /// The painted outline, in the item's own units.
    pub body: Outline,
    /// The clickable outline where it differs from the body.
    pub hit: Option<Outline>,
    /// Screen bounds of the body.
    pub bounds: Rect,
    pub key: StackKey,
}

impl ItemGeometry {
    /// Where the item's origin is painted.
    pub fn centre(&self) -> Vec2 {
        self.to_screen.translate
    }

    /// Where the item meets the ground on screen. It differs from the centre when raised.
    pub fn foot(&self, projector: &Projector) -> Vec2 {
        projector.ground(self.ground)
    }

    pub fn hit_outline(&self) -> &Outline {
        self.hit.as_ref().unwrap_or(&self.body)
    }

    /// Whether a screen point lands on the clickable outline. An item smaller than
    /// `least_reach` on screen answers within that distance of its centre.
    pub fn hits(&self, at: Vec2, least_reach: f32) -> bool {
        let centre = self.centre();
        if length_of(at.x - centre.x, at.y - centre.y) <= least_reach && least_reach > 0.0 {
            return true;
        }
        let near = match &self.hit {
            None => rect_contains(self.bounds, at),
            Some(hit) => hit
                .mapped_bounds(&self.to_screen)
                .is_some_and(|bounds| rect_contains(grown(bounds, 0.01), at)),
        };
        near && self
            .to_screen
            .inverse()
            .is_some_and(|inverse| self.hit_outline().contains(inverse.apply(at)))
    }

    /// Where a screen ray from the centre leaves the painted body.
    pub fn edge_toward(&self, direction: Vec2) -> Option<Vec2> {
        let linear = Affine2 {
            translate: Vec2::ZERO,
            ..self.to_screen
        };
        let edge = self.body.edge_toward(linear.inverse()?.apply(direction))?;
        Some(self.to_screen.apply(edge))
    }

    /// The stretch of a screen line that lies inside the painted body, as shares of its length.
    pub fn line_inside(&self, a: Vec2, b: Vec2) -> Option<(f32, f32)> {
        let inverse = self.to_screen.inverse()?;
        self.body.line_inside(inverse.apply(a), inverse.apply(b))
    }

    /// Works the screen map and bounds out again. `placed` maps the item's own units to the
    /// world. Returns whether the item can be shown.
    pub(crate) fn project(&mut self, projector: &Projector, placed: &Affine2) -> bool {
        self.ground = placed.translate;
        self.to_screen = screen_map(projector, placed, self.lift, self.stance, self.sizing);
        if !self.to_screen.is_usable() {
            return false;
        }
        self.bounds = self
            .body
            .mapped_bounds(&self.to_screen)
            .unwrap_or_else(|| Rect::new(self.to_screen.translate, Size2::default()));
        rect_is_finite(self.bounds)
    }
}

/// The map from an item's own units to the screen.
pub fn screen_map(
    projector: &Projector,
    placed: &Affine2,
    lift: f32,
    stance: Stance,
    sizing: Sizing,
) -> Affine2 {
    let zoom = projector.zoom();
    let mut foot = projector.ground(placed.translate);
    foot.y -= lift * zoom;
    let size = match sizing {
        Sizing::World => zoom,
        Sizing::Screen => 1.0,
    };
    let scaled = |v: Vec2, by: f32| Vec2::new(v.x * by, v.y * by);
    let (x, y) = match stance {
        Stance::Upright => (placed.x, placed.y),
        Stance::Ground => {
            let ground = projector.ground_affine();
            let level = Affine2 {
                x: scaled(ground.x, 1.0 / zoom),
                y: scaled(ground.y, 1.0 / zoom),
                translate: Vec2::ZERO,
            };
            (level.turn(placed.x), level.turn(placed.y))
        },
    };
    Affine2 {
        x: scaled(x, size),
        y: scaled(y, size),
        translate: foot,
    }
}

/// An item's own transform inside its space, as one map to the world.
pub fn placed_in_world(space: &Transform2, item: &Transform2) -> Affine2 {
    Affine2::from_transform(&space.then(item))
}

#[cfg(test)]
#[path = "geometry_tests.rs"]
mod tests;
