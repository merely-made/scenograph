//! Where the viewer stands: projection, its inverse and the moves that change it.

use sceno::{Size2, Vec2};
use serde::{Deserialize, Serialize};

use crate::geometry::{Affine2, length_of};

/// A view of the world plane. `offset` is where the world origin lands on screen, `zoom`
/// is screen units per world unit, `yaw` turns the ground and `tilt` foreshortens it, with
/// 1 looking straight down.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub offset: Vec2,
    pub zoom: f32,
    #[serde(default)]
    pub yaw: f32,
    #[serde(default = "looking_down")]
    pub tilt: f32,
}

fn looking_down() -> f32 {
    1.0
}

impl Default for Camera {
    fn default() -> Self {
        Self::flat(Vec2::ZERO, 1.0)
    }
}

/// How far a camera may go. `smallest_fit` is the zoom a fit may reach on a scene too wide
/// for the ordinary floor.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraLimits {
    pub zoom: (f32, f32),
    pub tilt: (f32, f32),
    pub smallest_fit: f32,
}

impl Default for CameraLimits {
    fn default() -> Self {
        Self {
            zoom: (0.1, 8.0),
            tilt: (0.05, 1.0),
            smallest_fit: 0.001,
        }
    }
}

impl CameraLimits {
    /// Holds a zoom inside the limits. `fitted` is the zoom that shows the whole scene, when
    /// known: a wide scene lowers the floor to it, so the view it was fitted to stays in reach.
    pub fn hold_zoom(&self, zoom: f32, fitted: Option<f32>) -> f32 {
        let (low, high) = self.zoom;
        if !zoom.is_finite() || zoom <= 0.0 {
            return 1.0_f32.clamp(low.min(high), high);
        }
        let floor = fitted
            .filter(|fit| fit.is_finite())
            .map_or(low, |fit| fit.max(self.smallest_fit).min(low));
        zoom.clamp(floor.min(high), high)
    }

    pub fn hold_tilt(&self, tilt: f32) -> f32 {
        let (low, high) = self.tilt;
        if tilt.is_finite() {
            tilt.clamp(low.min(high), high)
        } else {
            high
        }
    }
}

impl Camera {
    /// A camera looking straight down with no turn.
    pub fn flat(offset: Vec2, zoom: f32) -> Self {
        Self {
            offset,
            zoom,
            yaw: 0.0,
            tilt: 1.0,
        }
    }

    pub fn is_flat(&self) -> bool {
        self.yaw == 0.0 && self.tilt == 1.0
    }

    pub fn is_valid(&self) -> bool {
        let determinant = self.zoom * self.zoom * self.tilt;
        self.offset.x.is_finite()
            && self.offset.y.is_finite()
            && self.zoom.is_finite()
            && self.zoom >= f32::EPSILON
            && self.yaw.is_finite()
            && (f32::EPSILON..=1.0).contains(&self.tilt)
            && determinant.is_finite()
            && determinant > 0.0
    }

    /// The projection with its angles worked out once. `None` when the camera is unusable.
    pub fn projector(&self) -> Option<Projector> {
        self.is_valid().then(|| Projector::new(*self))
    }

    pub fn to_screen(&self, world: Vec2) -> Vec2 {
        Projector::new(*self).ground(world)
    }

    pub fn to_world(&self, screen: Vec2) -> Vec2 {
        Projector::new(*self).to_world(screen)
    }

    /// Scales about a screen point, which keeps showing the same world point.
    pub fn zoom_about(&mut self, at: Vec2, zoom: f32) {
        let under = self.to_world(at);
        self.zoom = zoom;
        self.hold_at(under, at);
    }

    pub fn pan(&mut self, by: Vec2) {
        self.offset.x += by.x;
        self.offset.y += by.y;
    }

    /// Turns and tilts about a screen point, which keeps showing the same world point.
    pub fn orbit_about(&mut self, at: Vec2, yaw: f32, tilt: f32) {
        let under = self.to_world(at);
        self.yaw = yaw;
        self.tilt = tilt;
        self.hold_at(under, at);
    }

    /// Moves the camera so that `world` lands on `screen`.
    pub fn hold_at(&mut self, world: Vec2, screen: Vec2) {
        let landed = self.to_screen(world);
        self.offset.x += screen.x - landed.x;
        self.offset.y += screen.y - landed.y;
    }

    /// Keeps the middle of the view on the same world point when the view changes size.
    pub fn resize(&mut self, from: Size2, to: Size2) {
        self.offset.x += (to.w - from.w) * 0.5;
        self.offset.y += (to.h - from.h) * 0.5;
    }
}

/// A camera ready to project many points. It computes in f64 with the same sine and cosine
/// on every host, so a native view and a web view agree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projector {
    camera: Camera,
    sin: f64,
    cos: f64,
}

impl Projector {
    fn new(camera: Camera) -> Self {
        let (sin, cos) = libm::sincos(f64::from(camera.yaw));
        Self { camera, sin, cos }
    }

    pub fn camera(&self) -> Camera {
        self.camera
    }

    pub fn zoom(&self) -> f32 {
        self.camera.zoom
    }

    fn turned(&self, world: Vec2) -> (f64, f64) {
        let (x, y) = (f64::from(world.x), f64::from(world.y));
        (x * self.cos - y * self.sin, x * self.sin + y * self.cos)
    }

    /// Where a point on the ground lands on screen.
    pub fn ground(&self, world: Vec2) -> Vec2 {
        let (across, down) = self.turned(world);
        let zoom = f64::from(self.camera.zoom);
        Vec2::new(
            (across * zoom + f64::from(self.camera.offset.x)) as f32,
            (down * f64::from(self.camera.tilt) * zoom + f64::from(self.camera.offset.y)) as f32,
        )
    }

    pub fn to_world(&self, screen: Vec2) -> Vec2 {
        let zoom = f64::from(self.camera.zoom.max(f32::EPSILON));
        let tilt = f64::from(self.camera.tilt.max(f32::EPSILON));
        let across = (f64::from(screen.x) - f64::from(self.camera.offset.x)) / zoom;
        let down = (f64::from(screen.y) - f64::from(self.camera.offset.y)) / (zoom * tilt);
        Vec2::new(
            (across * self.cos + down * self.sin) as f32,
            (down * self.cos - across * self.sin) as f32,
        )
    }

    /// How far a ground point is toward the viewer once the ground is turned.
    pub fn turned_down(&self, world: Vec2) -> f32 {
        self.turned(world).1 as f32
    }

    /// How near the viewer a ground point is, in whole world units.
    pub fn depth(&self, world: Vec2) -> i32 {
        self.turned(world).1.round() as i32
    }

    /// The map from the ground to the screen.
    pub fn ground_affine(&self) -> Affine2 {
        let zoom = f64::from(self.camera.zoom);
        let down = zoom * f64::from(self.camera.tilt);
        Affine2 {
            x: Vec2::new((self.cos * zoom) as f32, (self.sin * down) as f32),
            y: Vec2::new((-self.sin * zoom) as f32, (self.cos * down) as f32),
            translate: self.camera.offset,
        }
    }
}

/// The run-on after a pan or a flick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Glide {
    pub velocity: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GlideSettings {
    /// The share of the speed kept each step.
    pub decay: f32,
    /// The speed below which the glide stops, in screen units a step.
    pub stop: f32,
}

impl Default for GlideSettings {
    fn default() -> Self {
        Self {
            decay: 0.85,
            stop: 0.05,
        }
    }
}

impl GlideSettings {
    /// How far a glide runs for each unit of starting speed.
    pub fn reach(&self) -> f32 {
        1.0 / (1.0 - self.decay.clamp(0.0, 0.999))
    }
}

impl Glide {
    pub fn is_moving(&self) -> bool {
        self.velocity != Vec2::ZERO
    }

    pub fn stop(&mut self) {
        self.velocity = Vec2::ZERO;
    }

    /// Moves the camera one step and slows down. Returns whether it is still moving.
    pub fn step(&mut self, camera: &mut Camera, settings: &GlideSettings) -> bool {
        if !self.is_moving() {
            return false;
        }
        camera.pan(self.velocity);
        self.velocity.x *= settings.decay;
        self.velocity.y *= settings.decay;
        if length_of(self.velocity.x, self.velocity.y) < settings.stop {
            self.stop();
        }
        self.is_moving()
    }
}

pub const SAVED_VIEW_VERSION: u32 = 1;

/// A view as an application stores it. The size lets the view reopen on the same world point
/// in a pane of another size.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedView {
    pub version: u32,
    pub camera: Camera,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<Size2>,
}

impl SavedView {
    pub fn new(camera: Camera, size: Size2) -> Self {
        Self {
            version: SAVED_VIEW_VERSION,
            camera,
            size: Some(size),
        }
    }

    /// The camera for a pane of this size. `None` when the stored view is from a newer
    /// version or cannot be shown.
    pub fn open(&self, size: Size2, limits: &CameraLimits) -> Option<Camera> {
        if self.version > SAVED_VIEW_VERSION || !self.camera.is_valid() {
            return None;
        }
        let mut camera = self.camera;
        camera.tilt = limits.hold_tilt(camera.tilt);
        if let Some(from) = self.size {
            camera.resize(from, size);
        }
        camera.is_valid().then_some(camera)
    }
}

#[cfg(test)]
#[path = "camera_tests.rs"]
mod tests;
