//! One way to frame content, with every surface's choices as settings.

use sceno::{Rect, Size2, Vec2};
use serde::{Deserialize, Serialize};

use crate::camera::{Camera, Projector};
use crate::geometry::{centre_of, far_corner};

/// What a fit has to show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FitExtent {
    /// The items' centres.
    Centres,
    /// The items' painted bodies.
    #[default]
    Bodies,
    /// The bounds the scene declares.
    SceneBounds,
    /// The declared bounds and the bodies outside them.
    BoundsAndBodies,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Insets {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Insets {
    pub fn all(by: f32) -> Self {
        Self {
            left: by,
            right: by,
            top: by,
            bottom: by,
        }
    }
}

/// Whether insets are screen units left clear or world units added around the content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InsetSpace {
    #[default]
    Screen,
    World,
}

/// Where the content sits when the view has room to spare.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    Start,
    #[default]
    Centre,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FitSettings {
    pub extent: FitExtent,
    pub insets: Insets,
    pub inset_space: InsetSpace,
    /// The least and most zoom a fit may give.
    pub scale: (Option<f32>, Option<f32>),
    /// Across, then down.
    pub align: (Align, Align),
    /// Fit what the camera's turn and tilt show, rather than the flat plane.
    pub follow_camera: bool,
    /// Content smaller than this counts as this large, so one point does not zoom without end.
    pub least_span: Size2,
}

impl Default for FitSettings {
    fn default() -> Self {
        Self {
            extent: FitExtent::Bodies,
            insets: Insets::default(),
            inset_space: InsetSpace::Screen,
            scale: (None, None),
            align: (Align::Centre, Align::Centre),
            follow_camera: true,
            least_span: Size2 { w: 1.0, h: 1.0 },
        }
    }
}

impl FitSettings {
    /// The map's fit: page centres with 160 world units clear on each side.
    pub fn map() -> Self {
        Self {
            extent: FitExtent::Centres,
            insets: Insets::all(160.0),
            inset_space: InsetSpace::World,
            scale: (Some(0.001), Some(8.0)),
            least_span: Size2 { w: 0.0, h: 0.0 },
            ..Self::default()
        }
    }

    /// A board's fit: the whole scene below the caller's margins, never enlarged, hung from
    /// the top.
    pub fn board(insets: Insets) -> Self {
        Self {
            extent: FitExtent::SceneBounds,
            insets,
            scale: (None, Some(1.0)),
            align: (Align::Centre, Align::Start),
            follow_camera: false,
            ..Self::default()
        }
    }

    /// A swatch's fit: every body inside the leaf's inset.
    pub fn swatch(inset: f32) -> Self {
        Self {
            insets: Insets::all(inset),
            ..Self::default()
        }
    }
}

/// Gathers what a fit has to show, in screen axes at a zoom of one.
#[derive(Clone, Copy, Debug)]
pub struct Extent {
    level: Projector,
    low: Vec2,
    high: Vec2,
    /// Room for bodies that keep their screen size at any zoom.
    fixed: Vec2,
}

impl Extent {
    /// Starts empty. `None` when the camera cannot project.
    pub fn new(camera: &Camera, settings: &FitSettings) -> Option<Self> {
        let level = if settings.follow_camera {
            Camera {
                offset: Vec2::ZERO,
                zoom: 1.0,
                ..*camera
            }
        } else {
            Camera::default()
        };
        Some(Self {
            level: level.projector()?,
            low: Vec2::new(f32::INFINITY, f32::INFINITY),
            high: Vec2::new(f32::NEG_INFINITY, f32::NEG_INFINITY),
            fixed: Vec2::ZERO,
        })
    }

    pub fn level(&self) -> &Projector {
        &self.level
    }

    /// Adds a ground point. Points that are not finite are left out.
    pub fn add_point(&mut self, world: Vec2) {
        let at = self.level.ground(world);
        self.add(at, at);
    }

    /// Adds a flat world rectangle.
    pub fn add_ground(&mut self, rect: Rect) {
        let far = far_corner(rect);
        for (x, y) in [
            (rect.origin.x, rect.origin.y),
            (far.x, rect.origin.y),
            (far.x, far.y),
            (rect.origin.x, far.y),
        ] {
            self.add_point(Vec2::new(x, y));
        }
    }

    /// Adds a rectangle already projected at a zoom of one.
    pub fn add_projected(&mut self, rect: Rect) {
        self.add(rect.origin, far_corner(rect));
    }

    /// Adds a body that keeps this screen size around its foot.
    pub fn add_fixed(&mut self, world: Vec2, size: Size2) {
        self.add_point(world);
        if size.w.is_finite() && size.h.is_finite() {
            self.fixed.x = self.fixed.x.max(size.w * 0.5);
            self.fixed.y = self.fixed.y.max(size.h * 0.5);
        }
    }

    fn add(&mut self, low: Vec2, high: Vec2) {
        if [low.x, low.y, high.x, high.y]
            .into_iter()
            .all(f32::is_finite)
        {
            self.low = Vec2::new(self.low.x.min(low.x), self.low.y.min(low.y));
            self.high = Vec2::new(self.high.x.max(high.x), self.high.y.max(high.y));
        }
    }

    pub fn bounds(&self) -> Option<Rect> {
        (self.low.x <= self.high.x && self.low.y <= self.high.y).then(|| {
            Rect::new(
                self.low,
                Size2::new(self.high.x - self.low.x, self.high.y - self.low.y),
            )
        })
    }

    /// The camera that shows what was gathered in a view of `size`. It keeps `camera`'s turn
    /// and tilt. `None` when nothing was gathered or the view has no room.
    pub fn fit(&self, camera: &Camera, size: Size2, settings: &FitSettings) -> Option<Camera> {
        let bounds = self.bounds()?;
        let insets = settings.insets;
        let across = [insets.left, insets.right, self.fixed.x];
        let down = [insets.top, insets.bottom, self.fixed.y];
        let x = Axis::new(
            bounds.size.w,
            settings.least_span.w,
            size.w,
            across,
            settings,
        );
        let y = Axis::new(bounds.size.h, settings.least_span.h, size.h, down, settings);
        let mut zoom = (x.room / x.span).min(y.room / y.span);
        if let Some(least) = settings.scale.0 {
            zoom = zoom.max(least);
        }
        if let Some(most) = settings.scale.1 {
            zoom = zoom.min(most);
        }
        if !zoom.is_finite() || zoom <= 0.0 {
            return None;
        }
        let middle = centre_of(bounds);
        let fitted = Camera {
            offset: Vec2::new(
                x.offset(settings.align.0, zoom, bounds.origin.x, middle.x),
                y.offset(settings.align.1, zoom, bounds.origin.y, middle.y),
            ),
            zoom,
            ..*camera
        };
        fitted.is_valid().then_some(fitted)
    }
}

/// One direction of a fit.
struct Axis {
    /// Length of the content.
    length: f32,
    /// World length that has to fit in `room`.
    span: f32,
    /// Screen length for the content, starting at `start`.
    room: f32,
    start: f32,
    /// World units kept clear before and after the content.
    clear: (f32, f32),
}

impl Axis {
    fn new(
        length: f32,
        least: f32,
        view: f32,
        [before, after, fixed]: [f32; 3],
        settings: &FitSettings,
    ) -> Self {
        let counted = length.max(least);
        match settings.inset_space {
            InsetSpace::Screen => Self {
                length,
                span: counted,
                room: view - before - after - fixed * 2.0,
                start: before + fixed,
                clear: (0.0, 0.0),
            },
            InsetSpace::World => Self {
                length,
                span: counted + before + after,
                room: view - fixed * 2.0,
                start: fixed,
                clear: (before, after),
            },
        }
    }

    fn offset(&self, align: Align, zoom: f32, low: f32, middle: f32) -> f32 {
        let (before, after) = self.clear;
        match align {
            Align::Start => self.start - (low - before) * zoom,
            Align::Centre => {
                self.start + self.room * 0.5 - (middle + (after - before) * 0.5) * zoom
            },
            Align::End => self.start + self.room - (low + self.length + after) * zoom,
        }
    }
}

/// Fits ground points: the shortest way to frame a set of positions.
pub fn fit_points(
    camera: &Camera,
    size: Size2,
    points: impl IntoIterator<Item = Vec2>,
    settings: &FitSettings,
) -> Option<Camera> {
    let mut extent = Extent::new(camera, settings)?;
    for point in points {
        extent.add_point(point);
    }
    extent.fit(camera, size, settings)
}

/// Uniform fit into a fractional leaf. Subtract the centre before scaling:
/// adding a large camera translation first loses precision on small leaves.
pub fn centred_units<I: IntoIterator<Item = Vec2>>(
    points: I,
    size: Size2,
    margin: Vec2,
    least_span: Size2,
) -> Option<impl Fn(Vec2) -> Vec2 + use<I>> {
    if !(size.w > 0. && size.h > 0.) {
        return None;
    }
    let settings = FitSettings {
        insets: Insets {
            left: margin.x,
            right: margin.x,
            top: margin.y,
            bottom: margin.y,
        },
        least_span,
        ..Default::default()
    };
    let camera = Camera::default();
    let mut extent = Extent::new(&camera, &settings)?;
    for point in points {
        extent.add_point(point);
    }
    let zoom = extent.fit(&camera, size, &settings)?.zoom;
    let centre = Vec2::new(
        (extent.low.x + extent.high.x) * 0.5,
        (extent.low.y + extent.high.y) * 0.5,
    );
    Some(move |at: Vec2| {
        Vec2::new(
            0.5 + (at.x - centre.x) * zoom / size.w,
            0.5 + (at.y - centre.y) * zoom / size.h,
        )
    })
}

/// Fits a flat world rectangle, such as a scene's declared bounds.
pub fn fit_rect(
    camera: &Camera,
    size: Size2,
    rect: Rect,
    settings: &FitSettings,
) -> Option<Camera> {
    let mut extent = Extent::new(camera, settings)?;
    extent.add_ground(rect);
    extent.fit(camera, size, settings)
}

#[cfg(test)]
#[path = "fit_tests.rs"]
mod tests;
