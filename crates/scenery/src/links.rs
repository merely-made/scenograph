//! Where a relation runs on screen: its ends, parallel lanes, loops back to the same item,
//! and the distance from a point to it.

use sceno::{InstanceId, LinkStratum, Rect, RoutedRelation, Size2, Vec2};
use scenotime::{FoldId, RelationId};
use serde::{Deserialize, Serialize};

use crate::camera::Projector;
use crate::geometry::{
    Affine2, ItemGeometry, Outline, far_corner, length_of, rect_between, rect_contains,
};

/// What a link is attached to. A folded item's links go to whatever stands in for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LinkEnd {
    Item(InstanceId),
    /// A fold shown as a summary, which has no item of its own.
    Fold(FoldId),
}

/// Where a link meets a body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Attach {
    /// Runs to the middle and lets the body cover the end.
    Middle,
    /// Stops at the painted edge.
    #[default]
    Edge,
    /// Stops at the edge of polygons and runs under everything else.
    PolygonEdge,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LinkSettings {
    pub attach: Attach,
    /// Distance between parallel links, in world units.
    pub lane: f32,
    /// How far a loop stands off its body: a share of the body's half size, then screen units.
    pub loop_reach: (f32, f32),
    /// Lift, in screen units, from which a link meets the item's foot instead of its body.
    pub raised_from: f32,
}

impl Default for LinkSettings {
    fn default() -> Self {
        Self {
            attach: Attach::Edge,
            lane: 6.0,
            loop_reach: (1.65, 8.0),
            raised_from: 0.5,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LinkPath {
    Straight([Vec2; 2]),
    Bent(Vec<Vec2>),
}

impl LinkPath {
    pub fn points(&self) -> &[Vec2] {
        match self {
            Self::Straight(points) => points,
            Self::Bent(points) => points,
        }
    }
}

/// A relation as it is painted and clicked, in screen units.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkGeometry {
    pub relation: RelationId,
    pub from: LinkEnd,
    pub to: LinkEnd,
    pub path: LinkPath,
}

impl LinkGeometry {
    pub fn is_loop(&self) -> bool {
        self.from == self.to
    }

    pub fn distance_to(&self, at: Vec2) -> f32 {
        self.path
            .points()
            .windows(2)
            .map(|pair| distance_to_line(at, pair[0], pair[1]))
            .fold(f32::INFINITY, f32::min)
    }

    /// Whether any part of the link lies in a rectangle.
    pub fn meets(&self, rect: Rect) -> bool {
        self.path
            .points()
            .windows(2)
            .any(|pair| line_meets(pair[0], pair[1], rect))
    }

    /// The point and the direction at a share of the link's length.
    pub fn along(&self, share: f32) -> Option<(Vec2, Vec2)> {
        along(self.path.points(), share)
    }
}

/// The point and unit direction at a share of a path's length.
pub fn along(points: &[Vec2], share: f32) -> Option<(Vec2, Vec2)> {
    let length = |pair: &[Vec2]| length_of(pair[1].x - pair[0].x, pair[1].y - pair[0].y);
    let total: f32 = points.windows(2).map(length).sum();
    if !total.is_finite() || total <= f32::EPSILON || !share.is_finite() {
        return None;
    }
    let target = total * share.clamp(0.0, 1.0);
    let mut walked = 0.0;
    let mut last = None;
    for pair in points.windows(2) {
        let step = length(pair);
        if step <= f32::EPSILON {
            continue;
        }
        let toward = Vec2::new(
            (pair[1].x - pair[0].x) / step,
            (pair[1].y - pair[0].y) / step,
        );
        if target <= walked + step {
            let run = target - walked;
            let at = Vec2::new(pair[0].x + toward.x * run, pair[0].y + toward.y * run);
            return Some((at, toward));
        }
        walked += step;
        last = Some((pair[1], toward));
    }
    last
}

pub fn distance_to_line(at: Vec2, a: Vec2, b: Vec2) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let square = dx * dx + dy * dy;
    let share = if square <= f32::EPSILON {
        0.0
    } else {
        (((at.x - a.x) * dx + (at.y - a.y) * dy) / square).clamp(0.0, 1.0)
    };
    length_of(at.x - a.x - dx * share, at.y - a.y - dy * share)
}

fn line_meets(a: Vec2, b: Vec2, rect: Rect) -> bool {
    if rect_contains(rect, a) || rect_contains(rect, b) {
        return true;
    }
    let half = Vec2::new(rect.size.w * 0.5, rect.size.h * 0.5);
    let centre = Vec2::new(rect.origin.x + half.x, rect.origin.y + half.y);
    let local = |p: Vec2| Vec2::new(p.x - centre.x, p.y - centre.y);
    Outline::boxed(rect.size, 0.0)
        .line_inside(local(a), local(b))
        .is_some()
}

/// One end of a link as the view has it.
#[derive(Clone, Copy, Debug)]
pub struct EndPlace<'a> {
    pub end: LinkEnd,
    /// Position on the ground after motion.
    pub ground: Vec2,
    /// How far motion has carried it from its place in the scene.
    pub carried: Vec2,
    /// The item, when the end is one.
    pub item: Option<&'a ItemGeometry>,
    /// The disc on screen, when the end is a fold drawn as one: its middle and radius.
    pub disc: Option<(Vec2, f32)>,
}

impl EndPlace<'_> {
    fn is_raised(&self, zoom: f32, settings: &LinkSettings) -> bool {
        self.item
            .is_some_and(|item| (item.lift * zoom).abs() >= settings.raised_from)
    }

    fn clips(&self, settings: &LinkSettings) -> bool {
        match settings.attach {
            Attach::Middle => false,
            Attach::Edge => self.item.is_some() || self.disc.is_some(),
            Attach::PolygonEdge => self
                .item
                .is_some_and(|item| matches!(item.body, Outline::Unit { .. } | Outline::Shape(_))),
        }
    }

    /// The stretch of a screen line that lies under what is drawn at this end.
    fn line_inside(&self, a: Vec2, b: Vec2) -> Option<(f32, f32)> {
        if let Some(item) = self.item {
            return item.line_inside(a, b);
        }
        let (middle, radius) = self.disc?;
        let local = |p: Vec2| Vec2::new(p.x - middle.x, p.y - middle.y);
        let size = Size2::new(radius * 2.0, radius * 2.0);
        Outline::Ellipse { size }.line_inside(local(a), local(b))
    }
}

/// Where a relation sits among those joining the same two ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lane {
    pub index: u32,
    pub count: u32,
}

impl Lane {
    /// Offset from the middle, in lanes.
    fn offset(self) -> f32 {
        self.index as f32 - (self.count.max(1) - 1) as f32 * 0.5
    }
}

/// Works out one link. `space` maps the relation's own space to the world. A route in the
/// scene keeps its shape: when motion has carried its ends, the bends follow in proportion.
/// `None` when either end cannot be placed.
pub fn place_link(
    projector: &Projector,
    id: RelationId,
    relation: &RoutedRelation,
    space: &Affine2,
    (from, to): (EndPlace<'_>, EndPlace<'_>),
    lane: Lane,
    settings: &LinkSettings,
) -> Option<LinkGeometry> {
    let link = |path| {
        Some(LinkGeometry {
            relation: id,
            from: from.end,
            to: to.end,
            path,
        })
    };
    if from.end == to.end {
        let left = relation
            .link_key
            .as_ref()
            .map_or(lane.index.is_multiple_of(2), |key| {
                key.stratum == LinkStratum::Surface
            });
        return link(LinkPath::Bent(loop_path(projector, &from, left, settings)?));
    }
    let mut world = vec![from.ground, to.ground];
    if relation.points.len() > 2 {
        let routed = relation.points.iter().map(|&p| space.apply(p));
        world = carried_route(routed.collect(), from.carried, to.carried);
    }
    if lane.count > 1 {
        shift_sideways(&mut world, from.end > to.end, lane.offset() * settings.lane);
    }
    let mut points: Vec<Vec2> = world.into_iter().map(|p| projector.ground(p)).collect();
    if !points.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
        return None;
    }
    let zoom = projector.zoom();
    if settings.attach != Attach::Middle {
        let clip = |end: &EndPlace<'_>, points: &mut Vec<Vec2>| {
            if end.clips(settings) && !end.is_raised(zoom, settings) {
                clip_start(points, end);
            }
        };
        let whole = (points[0], points[points.len() - 1]);
        clip(&from, &mut points);
        points.reverse();
        clip(&to, &mut points);
        points.reverse();
        if points.len() == 2 && turned_round(&points, whole) {
            let middle = Vec2::new(
                (points[0].x + points[1].x) * 0.5,
                (points[0].y + points[1].y) * 0.5,
            );
            points = vec![middle, middle];
        }
    }
    link(match points[..] {
        [a, b] => LinkPath::Straight([a, b]),
        _ => LinkPath::Bent(points),
    })
}

fn turned_round(points: &[Vec2], (a, b): (Vec2, Vec2)) -> bool {
    let (from, to) = (points[0], points[1]);
    (to.x - from.x) * (b.x - a.x) + (to.y - from.y) * (b.y - a.y) <= 0.0
}

fn carried_route(mut route: Vec<Vec2>, from: Vec2, to: Vec2) -> Vec<Vec2> {
    if from == Vec2::ZERO && to == Vec2::ZERO {
        return route;
    }
    let mut walked = vec![0.0_f32];
    for pair in route.windows(2) {
        let step = length_of(pair[1].x - pair[0].x, pair[1].y - pair[0].y);
        walked.push(walked[walked.len() - 1] + step);
    }
    let total = walked[walked.len() - 1].max(f32::EPSILON);
    for (point, walked) in route.iter_mut().zip(walked) {
        let share = walked / total;
        point.x += from.x + (to.x - from.x) * share;
        point.y += from.y + (to.y - from.y) * share;
    }
    route
}

/// Moves a path sideways. `flipped` keeps the side the same whichever end comes first.
fn shift_sideways(points: &mut [Vec2], flipped: bool, by: f32) {
    let (Some(&a), Some(&b)) = (points.first(), points.last()) else {
        return;
    };
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length = length_of(dx, dy);
    if length <= f32::EPSILON {
        return;
    }
    let by = if flipped { -by } else { by } / length;
    for point in points {
        point.x -= dy * by;
        point.y += dx * by;
    }
}

/// Cuts away the part of a path that lies under the body it starts in.
fn clip_start(points: &mut Vec<Vec2>, start: &EndPlace<'_>) {
    let left_at = (1..points.len()).rev().find_map(|index| {
        let (a, b) = (points[index - 1], points[index]);
        let (_, leaves) = start.line_inside(a, b)?;
        let at = Vec2::new(a.x + (b.x - a.x) * leaves, a.y + (b.y - a.y) * leaves);
        Some((index, at))
    });
    if let Some((index, at)) = left_at {
        points.drain(..index - 1);
        points[0] = at;
    }
}

/// A loop over the top of a body, or out from the foot of a raised one.
fn loop_path(
    projector: &Projector,
    end: &EndPlace<'_>,
    left: bool,
    settings: &LinkSettings,
) -> Option<Vec<Vec2>> {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
    const STEPS: usize = 16;
    const CLEAR: f32 = 0.18;
    let item = end.item?;
    let half = item.bounds.size.w.max(item.bounds.size.h) * 0.5;
    let (share, more) = settings.loop_reach;
    let points: Vec<Vec2> = if end.is_raised(projector.zoom(), settings) {
        let foot = item.foot(projector);
        let lift = (foot.y - item.centre().y).abs();
        let radius = (half + lift + more).max(half * 2.0);
        let side = if left { -1.0 } else { 1.0 };
        (0..=STEPS * 2)
            .map(|step| {
                let angle = PI * step as f32 / (STEPS * 2) as f32;
                let sine = if step == STEPS * 2 {
                    0.0
                } else {
                    libm::sinf(angle)
                };
                Vec2::new(
                    foot.x + side * radius * sine,
                    foot.y + radius * sine * (1.0 + 0.5 * libm::cosf(angle)),
                )
            })
            .collect()
    } else {
        let (start, stop) = if left {
            (-3.0 * FRAC_PI_4 + CLEAR, -FRAC_PI_2 - CLEAR)
        } else {
            (-FRAC_PI_2 + CLEAR, -FRAC_PI_4 - CLEAR)
        };
        let centre = item.centre();
        let radius = half * share + more;
        let ray = |angle: f32| Vec2::new(libm::cosf(angle), libm::sinf(angle));
        let arc = (0..=STEPS).map(|step| {
            let toward = ray(start + (stop - start) * step as f32 / STEPS as f32);
            Vec2::new(centre.x + toward.x * radius, centre.y + toward.y * radius)
        });
        std::iter::once(item.edge_toward(ray(start))?)
            .chain(arc)
            .chain(std::iter::once(item.edge_toward(ray(stop))?))
            .collect()
    };
    points
        .iter()
        .all(|p| p.x.is_finite() && p.y.is_finite())
        .then_some(points)
}

/// Screen bounds of a path.
pub(crate) fn path_bounds(points: &[Vec2]) -> Option<Rect> {
    let first = *points.first()?;
    let (low, high) = points.iter().fold((first, first), |(low, high), p| {
        (
            Vec2::new(low.x.min(p.x), low.y.min(p.y)),
            Vec2::new(high.x.max(p.x), high.y.max(p.y)),
        )
    });
    let bounds = rect_between(low, high);
    far_corner(bounds).x.is_finite().then_some(bounds)
}

#[cfg(test)]
#[path = "links_tests.rs"]
mod tests;
