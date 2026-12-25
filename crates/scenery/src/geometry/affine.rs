use sceno::{Rect, Size2, Transform2, Vec2};
use serde::{Deserialize, Serialize};

use super::length_of;

/// A 2D affine map. A point `p` lands at `x * p.x + y * p.y + translate`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Affine2 {
    /// Where a step of one along local x lands.
    pub x: Vec2,
    /// Where a step of one along local y lands.
    pub y: Vec2,
    pub translate: Vec2,
}

impl Default for Affine2 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Affine2 {
    pub const IDENTITY: Self = Self {
        x: Vec2 { x: 1.0, y: 0.0 },
        y: Vec2 { x: 0.0, y: 1.0 },
        translate: Vec2::ZERO,
    };

    /// A uniform scale followed by a move.
    pub fn placed(scale: f32, translate: Vec2) -> Self {
        Self {
            x: Vec2::new(scale, 0.0),
            y: Vec2::new(0.0, scale),
            translate,
        }
    }

    /// The same map as a scene transform.
    pub fn from_transform(transform: &Transform2) -> Self {
        let (sin, cos) = libm::sincosf(transform.rotate);
        let scale = transform.scale;
        Self {
            x: Vec2::new(cos * scale, sin * scale),
            y: Vec2::new(-sin * scale, cos * scale),
            translate: transform.translate,
        }
    }

    pub fn apply(&self, p: Vec2) -> Vec2 {
        let turned = self.turn(p);
        Vec2::new(turned.x + self.translate.x, turned.y + self.translate.y)
    }

    /// Applies the map to a direction, without the move.
    pub fn turn(&self, p: Vec2) -> Vec2 {
        Vec2::new(
            self.x.x * p.x + self.y.x * p.y,
            self.x.y * p.x + self.y.y * p.y,
        )
    }

    /// `self` after `inner`.
    pub fn then(&self, inner: &Self) -> Self {
        Self {
            x: self.turn(inner.x),
            y: self.turn(inner.y),
            translate: self.apply(inner.translate),
        }
    }

    pub fn determinant(&self) -> f32 {
        self.x.x * self.y.y - self.x.y * self.y.x
    }

    /// Whether every part is finite and the map can be undone.
    pub fn is_usable(&self) -> bool {
        let determinant = self.determinant();
        determinant.is_finite()
            && determinant != 0.0
            && self.translate.x.is_finite()
            && self.translate.y.is_finite()
    }

    pub fn inverse(&self) -> Option<Self> {
        if !self.is_usable() {
            return None;
        }
        let determinant = self.determinant();
        let x = Vec2::new(self.y.y / determinant, -self.x.y / determinant);
        let y = Vec2::new(-self.y.x / determinant, self.x.x / determinant);
        let turned = Self {
            x,
            y,
            translate: Vec2::ZERO,
        }
        .turn(self.translate);
        let inverse = Self {
            x,
            y,
            translate: Vec2::new(-turned.x, -turned.y),
        };
        inverse.is_usable().then_some(inverse)
    }

    /// The upright box around a mapped rectangle.
    pub fn bounds_of(&self, rect: Rect) -> Rect {
        let half = Vec2::new(rect.size.w * 0.5, rect.size.h * 0.5);
        let centre = self.apply(Vec2::new(rect.origin.x + half.x, rect.origin.y + half.y));
        let reach = Vec2::new(
            (self.x.x * half.x).abs() + (self.y.x * half.y).abs(),
            (self.x.y * half.x).abs() + (self.y.y * half.y).abs(),
        );
        Rect::new(
            Vec2::new(centre.x - reach.x, centre.y - reach.y),
            Size2::new(reach.x * 2.0, reach.y * 2.0),
        )
    }

    /// The larger of the two axis lengths, for scaling a width or a radius.
    pub fn stretch(&self) -> f32 {
        let along_x = length_of(self.x.x, self.x.y);
        let along_y = length_of(self.y.x, self.y.y);
        along_x.max(along_y)
    }
}
