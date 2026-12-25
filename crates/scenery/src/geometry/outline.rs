use std::sync::Arc;

use sceno::{Footprint, Rect, Size2, Vec2};
use scenograph::presentation::{Body, Silhouette};

use super::{Affine2, length_of};

/// The shape an item is painted and clicked with, in its own units around its own origin.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Outline {
    /// Covers nothing.
    #[default]
    Nothing,
    /// A box with rounded corners. A radius of zero leaves them square.
    Box {
        size: Size2,
        radius: f32,
    },
    Ellipse {
        size: Size2,
    },
    /// A convex shape given in a unit box and stretched to `size`.
    Unit {
        points: &'static [(f32, f32)],
        size: Size2,
    },
    /// A polygon or a wide path from the scene.
    Shape(Arc<Footprint>),
}

impl Outline {
    pub fn boxed(size: Size2, radius: f32) -> Self {
        let most = size.w.min(size.h).max(0.0) * 0.5;
        Self::Box {
            size,
            radius: if radius.is_finite() {
                radius.clamp(0.0, most)
            } else {
                0.0
            },
        }
    }

    /// The outline of a scene footprint. A point covers nothing.
    pub fn of_footprint(footprint: &Footprint) -> Self {
        match footprint {
            Footprint::Point => Self::Nothing,
            Footprint::Circle { radius } => Self::Ellipse {
                size: Size2::new(radius * 2.0, radius * 2.0),
            },
            Footprint::Rect { size } => Self::boxed(*size, 0.0),
            shape @ (Footprint::Polygon { .. } | Footprint::Path { .. }) => {
                Self::Shape(Arc::new(shape.clone()))
            },
        }
    }

    pub fn of_silhouette(silhouette: Silhouette, size: Size2, radius: f32) -> Self {
        match (silhouette.outline(), silhouette) {
            (Some(points), _) => Self::Unit { points, size },
            (None, Silhouette::Circle) => Self::Ellipse { size },
            (None, Silhouette::RoundedSquare) => Self::boxed(size, radius),
            (None, _) => Self::boxed(size, 0.0),
        }
    }

    /// The outline of an item whose mark wears `body`. A silhouette fills the footprint's
    /// bounds; without one the footprint itself is the outline.
    pub fn of_body(body: Body, footprint: &Footprint, radius: f32) -> Self {
        match (body, footprint.bounds()) {
            (Body::Silhouette(silhouette), Some(bounds)) => {
                Self::of_silhouette(silhouette, bounds.size, radius)
            },
            (Body::None | Body::Hull, _) if radius > 0.0 => match footprint {
                Footprint::Rect { size } => Self::boxed(*size, radius),
                other => Self::of_footprint(other),
            },
            _ => Self::of_footprint(footprint),
        }
    }

    /// The outline moved outward by `by` in its own units, or inward when negative. A shape
    /// from the scene stays as it is.
    pub fn grown(&self, by: f32) -> Self {
        let larger =
            |size: &Size2| Size2::new((size.w + by * 2.0).max(0.0), (size.h + by * 2.0).max(0.0));
        match self {
            Self::Box { size, radius } => {
                let radius = if *radius > 0.0 { radius + by } else { 0.0 };
                Self::boxed(larger(size), radius.max(0.0))
            },
            Self::Ellipse { size } => Self::Ellipse { size: larger(size) },
            Self::Unit { points, size } => Self::Unit {
                points,
                size: larger(size),
            },
            Self::Nothing | Self::Shape(_) => self.clone(),
        }
    }

    pub fn is_nothing(&self) -> bool {
        self.bounds().is_none()
    }

    pub fn bounds(&self) -> Option<Rect> {
        match self {
            Self::Nothing => None,
            Self::Box { size, .. } | Self::Ellipse { size } | Self::Unit { size, .. } => {
                let usable =
                    size.w.is_finite() && size.h.is_finite() && size.w > 0.0 && size.h > 0.0;
                usable.then(|| Rect::new(Vec2::new(-size.w * 0.5, -size.h * 0.5), *size))
            },
            Self::Shape(shape) => shape.bounds(),
        }
    }

    pub fn contains(&self, p: Vec2) -> bool {
        match self {
            Self::Nothing => false,
            Self::Box { size, radius } => {
                let (dx, dy) = (p.x.abs(), p.y.abs());
                let (hw, hh) = (size.w * 0.5, size.h * 0.5);
                if !(dx <= hw && dy <= hh) {
                    return false;
                }
                let ox = (dx - (hw - radius)).max(0.0);
                let oy = (dy - (hh - radius)).max(0.0);
                *radius == 0.0 || length_of(ox, oy) <= *radius
            },
            Self::Ellipse { size } => {
                let (hw, hh) = (size.w * 0.5, size.h * 0.5);
                p.x * p.x * hh * hh + p.y * p.y * hw * hw <= hw * hw * hh * hh && hw > 0.0
            },
            Self::Unit { points, size } => {
                let p = (
                    f64::from(p.x) / f64::from(size.w),
                    f64::from(p.y) / f64::from(size.h),
                );
                unit_edges(points).all(|(start, edge)| cross(edge, sub(p, start)) >= 0.0)
            },
            Self::Shape(shape) => shape.contains(p),
        }
    }

    /// The upright box around the outline once mapped.
    pub fn mapped_bounds(&self, map: &Affine2) -> Option<Rect> {
        let around = |reach: Vec2| {
            Rect::new(
                Vec2::new(map.translate.x - reach.x, map.translate.y - reach.y),
                Size2::new(reach.x * 2.0, reach.y * 2.0),
            )
        };
        self.bounds()?;
        match self {
            Self::Nothing => None,
            Self::Box { size, radius } => {
                let (hw, hh) = (size.w * 0.5 - radius, size.h * 0.5 - radius);
                let row = |x: f32, y: f32| {
                    x.abs() * hw
                        + y.abs() * hh
                        + if *radius > 0.0 {
                            radius * length_of(x, y)
                        } else {
                            0.0
                        }
                };
                Some(around(Vec2::new(
                    row(map.x.x, map.y.x),
                    row(map.x.y, map.y.y),
                )))
            },
            Self::Ellipse { size } => {
                let (hw, hh) = (size.w * 0.5, size.h * 0.5);
                Some(around(Vec2::new(
                    length_of(map.x.x * hw, map.y.x * hh),
                    length_of(map.x.y * hw, map.y.y * hh),
                )))
            },
            Self::Unit { points, size } => bounds_of(
                points
                    .iter()
                    .map(|&(x, y)| map.apply(Vec2::new(x * size.w, y * size.h))),
            ),
            Self::Shape(shape) => match shape.as_ref() {
                Footprint::Polygon { points } => bounds_of(points.iter().map(|&p| map.apply(p))),
                other => other.bounds().map(|bounds| map.bounds_of(bounds)),
            },
        }
    }

    /// The stretch of the line from `a` to `b` that lies inside, as shares of its length:
    /// where it first enters and where it last leaves.
    pub fn line_inside(&self, a: Vec2, b: Vec2) -> Option<(f32, f32)> {
        if ![a.x, a.y, b.x, b.y].into_iter().all(f32::is_finite) {
            return None;
        }
        match self {
            Self::Nothing => None,
            Self::Box { size, radius } if *radius <= 0.0 => {
                line_in_box(a, b, size.w * 0.5, size.h * 0.5)
            },
            Self::Box { size, radius } => {
                let (hw, hh) = (size.w * 0.5, size.h * 0.5);
                let (iw, ih) = (hw - radius, hh - radius);
                let corners = [(-iw, -ih), (iw, -ih), (iw, ih), (-iw, ih)];
                let discs = corners
                    .into_iter()
                    .filter_map(|corner| line_in_ellipse(a, b, corner, *radius, *radius));
                [line_in_box(a, b, iw, hh), line_in_box(a, b, hw, ih)]
                    .into_iter()
                    .flatten()
                    .chain(discs)
                    .reduce(|held, next| (held.0.min(next.0), held.1.max(next.1)))
            },
            Self::Ellipse { size } => line_in_ellipse(a, b, (0.0, 0.0), size.w * 0.5, size.h * 0.5),
            Self::Unit { points, size } => line_in_unit(points, *size, a, b),
            Self::Shape(shape) => line_in_shape(shape, a, b),
        }
    }

    /// Where a ray from the origin of the outline leaves it.
    pub fn edge_toward(&self, direction: Vec2) -> Option<Vec2> {
        let bounds = self.bounds()?;
        let length = length_of(direction.x, direction.y);
        if !length.is_finite() || length <= f32::EPSILON {
            return None;
        }
        let far = bounds.origin.x.abs().max(bounds.origin.y.abs())
            + bounds.size.w.max(bounds.size.h) * 2.0;
        let end = Vec2::new(direction.x / length * far, direction.y / length * far);
        let (_, leaves) = self.line_inside(Vec2::ZERO, end)?;
        Some(Vec2::new(end.x * leaves, end.y * leaves))
    }
}

fn bounds_of(points: impl Iterator<Item = Vec2>) -> Option<Rect> {
    let (mut low, mut high) = (
        Vec2::new(f32::INFINITY, f32::INFINITY),
        Vec2::new(f32::NEG_INFINITY, f32::NEG_INFINITY),
    );
    for p in points {
        low = Vec2::new(low.x.min(p.x), low.y.min(p.y));
        high = Vec2::new(high.x.max(p.x), high.y.max(p.y));
    }
    (low.x <= high.x && low.y <= high.y)
        .then(|| Rect::new(low, Size2::new(high.x - low.x, high.y - low.y)))
}

fn sub(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (a.0 - b.0, a.1 - b.1)
}

fn cross(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

fn unit_edges(points: &[(f32, f32)]) -> impl Iterator<Item = ((f64, f64), (f64, f64))> + '_ {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(&(x, y), &(next_x, next_y))| {
            let start = (f64::from(x), f64::from(y));
            (start, sub((f64::from(next_x), f64::from(next_y)), start))
        })
}

fn line_in_box(a: Vec2, b: Vec2, half_width: f32, half_height: f32) -> Option<(f32, f32)> {
    let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
    for (from, to, half) in [(a.x, b.x, half_width), (a.y, b.y, half_height)] {
        let (from, half) = (f64::from(from), f64::from(half));
        let change = f64::from(to) - from;
        if change.abs() <= f64::EPSILON {
            if from.abs() > half {
                return None;
            }
            continue;
        }
        let (one, other) = ((-half - from) / change, (half - from) / change);
        enter = enter.max(one.min(other));
        leave = leave.min(one.max(other));
    }
    (enter <= leave).then_some((enter as f32, leave as f32))
}

fn line_in_ellipse(
    a: Vec2,
    b: Vec2,
    centre: (f32, f32),
    half_width: f32,
    half_height: f32,
) -> Option<(f32, f32)> {
    if half_width <= 0.0 || half_height <= 0.0 {
        return None;
    }
    let (hw, hh) = (f64::from(half_width), f64::from(half_height));
    let x = (f64::from(a.x) - f64::from(centre.0)) / hw;
    let y = (f64::from(a.y) - f64::from(centre.1)) / hh;
    let dx = (f64::from(b.x) - f64::from(a.x)) / hw;
    let dy = (f64::from(b.y) - f64::from(a.y)) / hh;
    let square = dx * dx + dy * dy;
    let outside = x * x + y * y - 1.0;
    if square <= f64::EPSILON {
        return (outside <= 0.0).then_some((0.0, 1.0));
    }
    let along = x * dx + y * dy;
    let discriminant = along * along - square * outside;
    if discriminant < 0.0 {
        return None;
    }
    let root = discriminant.sqrt();
    let enter = ((-along - root) / square).max(0.0);
    let leave = ((-along + root) / square).min(1.0);
    (enter <= leave).then_some((enter as f32, leave as f32))
}

fn line_in_unit(
    points: &'static [(f32, f32)],
    size: Size2,
    a: Vec2,
    b: Vec2,
) -> Option<(f32, f32)> {
    if size.w <= 0.0 || size.h <= 0.0 {
        return None;
    }
    let local = |p: Vec2| {
        (
            f64::from(p.x) / f64::from(size.w),
            f64::from(p.y) / f64::from(size.h),
        )
    };
    let (a, b) = (local(a), local(b));
    let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
    for (start, edge) in unit_edges(points) {
        let from = cross(edge, sub(a, start));
        let to = cross(edge, sub(b, start));
        match (from < 0.0, to < 0.0) {
            (true, true) => return None,
            (true, false) => enter = enter.max(from / (from - to)),
            (false, true) => leave = leave.min(from / (from - to)),
            (false, false) => {},
        }
        if enter > leave {
            return None;
        }
    }
    Some((enter as f32, leave as f32))
}

/// A polygon may be left and entered again, so this looks at every edge crossing.
fn line_in_shape(shape: &Footprint, a: Vec2, b: Vec2) -> Option<(f32, f32)> {
    let mut found: Option<(f32, f32)> = None;
    let mut keep = |low: f32, high: f32| {
        found = Some(found.map_or((low, high), |held| (held.0.min(low), held.1.max(high))));
    };
    if shape.contains(a) {
        keep(0.0, 0.0);
    }
    if shape.contains(b) {
        keep(1.0, 1.0);
    }
    match shape {
        Footprint::Polygon { points } if points.len() >= 3 => {
            for (index, &start) in points.iter().enumerate() {
                let end = points[(index + 1) % points.len()];
                if let Some(at) = crossing(a, b, start, end) {
                    keep(at, at);
                }
            }
        },
        Footprint::Path { points, width } => {
            let half = width * 0.5;
            for pair in points.windows(2) {
                let (dx, dy) = (pair[1].x - pair[0].x, pair[1].y - pair[0].y);
                let length = length_of(dx, dy);
                for end in pair {
                    if let Some((low, high)) = line_in_ellipse(a, b, (end.x, end.y), half, half) {
                        keep(low, high);
                    }
                }
                if length > f32::EPSILON {
                    let side = Vec2::new(-dy / length * half, dx / length * half);
                    for sign in [-1.0, 1.0] {
                        let shift = |p: Vec2| Vec2::new(p.x + side.x * sign, p.y + side.y * sign);
                        if let Some(at) = crossing(a, b, shift(pair[0]), shift(pair[1])) {
                            keep(at, at);
                        }
                    }
                }
            }
        },
        _ => {},
    }
    found
}

/// Where along `a..b` it crosses `c..d`.
fn crossing(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> Option<f32> {
    let point = |p: Vec2| (f64::from(p.x), f64::from(p.y));
    let (a, b, c, d) = (point(a), point(b), point(c), point(d));
    let (along, edge) = (sub(b, a), sub(d, c));
    let across = cross(along, edge);
    if across.abs() <= f64::EPSILON {
        return None;
    }
    let from = sub(c, a);
    let t = cross(from, edge) / across;
    let s = cross(from, along) / across;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&s)).then_some(t as f32)
}

#[cfg(test)]
#[path = "outline_tests.rs"]
mod tests;
