use paint_list_api::{
    ClipKind, ClipSpec, ColorF, CommonPlacement, LayoutPoint, LayoutRect, LayoutTransform,
    PaintCmd, PathCommand, PathData, PathItem, RectItem, StrokeCap, StrokeItem, StrokeJoin,
    StrokeStyle, TransformKind, TransformSpec,
};
use sceno::{Footprint, Rect, Vec2};

use super::Edge;
use crate::geometry::{Affine2, Outline, far_corner, grown, rect_between};

/// How far along a tangent a cubic reaches to draw a quarter circle.
const QUARTER: f32 = 0.552_284_8;

/// Collects commands and the screen bounds they cover.
#[derive(Clone, Debug, Default)]
pub struct Canvas {
    pub(super) commands: Vec<PaintCmd>,
    pub(super) bounds: Option<Rect>,
    /// From the units being drawn in to the screen.
    map: Option<Affine2>,
}

impl Canvas {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    pub fn commands(&self) -> &[PaintCmd] {
        &self.commands
    }

    /// Adds a command that covers `bounds`.
    pub fn push(&mut self, command: PaintCmd, bounds: Rect) {
        self.commands.push(command);
        self.cover(bounds);
    }

    /// Adds many commands that together cover `bounds`.
    pub fn extend(&mut self, commands: impl IntoIterator<Item = PaintCmd>, bounds: Rect) {
        self.commands.extend(commands);
        self.cover(bounds);
    }

    fn cover(&mut self, bounds: Rect) {
        let bounds = self.map.map_or(bounds, |map| map.bounds_of(bounds));
        self.bounds = Some(self.bounds.map_or(bounds, |held| joined(held, bounds)));
    }

    /// Fills an outline and draws its edge. The edge keeps its width whatever the map does.
    pub fn outline(
        &mut self,
        outline: &Outline,
        map: &Affine2,
        fill: Option<ColorF>,
        edge: Option<Edge>,
    ) {
        if fill.is_none() && edge.is_none() {
            return;
        }
        let Some(bounds) = outline.mapped_bounds(map) else {
            return;
        };
        if let Outline::Shape(shape) = outline
            && let Footprint::Path { points, width } = shape.as_ref()
        {
            self.wide_path(points, *width, map, bounds, fill, edge);
            return;
        }
        let square = matches!(outline, Outline::Box { radius, .. } if *radius <= 0.0);
        let level = map.x.y == 0.0 && map.y.x == 0.0;
        if let (true, true, Some(color), None) = (square, level, fill, edge) {
            let placement = CommonPlacement::new(layout_rect(bounds));
            self.push(PaintCmd::DrawRect(RectItem { placement, color }), bounds);
            return;
        }
        let Some(path) = path_of(outline, map) else {
            return;
        };
        let covered = edge.map_or(bounds, |edge| grown(bounds, edge.width * 0.5));
        let item = PathItem {
            placement: CommonPlacement::new(layout_rect(covered)),
            path,
            fill,
            stroke: edge.map(|edge| StrokeStyle {
                color: edge.color,
                width: edge.width,
                cap: StrokeCap::Butt,
                join: StrokeJoin::Miter,
                dash: edge.dash.map(|(on, off)| paint_list_api::DashPattern {
                    intervals: vec![on, off],
                    offset: 0.0,
                }),
            }),
        };
        self.push(PaintCmd::DrawPath(item), covered);
    }

    /// A path from the scene is a stroke in its own units, so tilting squashes it like any
    /// other shape. Its edge is drawn as a wider stroke beneath.
    fn wide_path(
        &mut self,
        points: &[Vec2],
        width: f32,
        map: &Affine2,
        bounds: Rect,
        fill: Option<ColorF>,
        edge: Option<Edge>,
    ) {
        let rim = edge.map(|edge| (edge.color, width + edge.width * 2.0 / map.stretch()));
        let strokes: Vec<PaintCmd> = rim
            .into_iter()
            .chain(fill.map(|color| (color, width)))
            .filter_map(|(color, width)| stroke(points, color, width))
            .collect();
        if strokes.is_empty() {
            return;
        }
        let covered = edge.map_or(bounds, |edge| grown(bounds, edge.width));
        self.commands.push(push_transform(map));
        self.commands.extend(strokes);
        self.commands.push(PaintCmd::PopTransform);
        self.cover(covered);
    }

    /// A line through screen points with round ends.
    pub fn line(&mut self, points: &[Vec2], color: ColorF, width: f32) {
        if let Some(command) = stroke(points, color, width)
            && let Some(bounds) = crate::links::path_bounds(points)
        {
            self.push(command, grown(bounds, width * 0.5));
        }
    }

    /// Draws in other units.
    pub fn within(&mut self, map: &Affine2, draw: impl FnOnce(&mut Self)) {
        let held = self.map;
        self.map = Some(held.map_or(*map, |outer| outer.then(map)));
        self.commands.push(push_transform(map));
        draw(self);
        self.commands.push(PaintCmd::PopTransform);
        self.map = held;
    }

    /// Draws inside an outline. What falls outside is neither shown nor counted as covered.
    pub fn clipped(&mut self, outline: &Outline, map: &Affine2, draw: impl FnOnce(&mut Self)) {
        let (Some(clip), Some(bounds)) = (clip_to(outline, map), outline.mapped_bounds(map)) else {
            return;
        };
        let held = self.bounds;
        self.commands.push(clip);
        draw(self);
        self.commands.push(PaintCmd::PopClip);
        self.bounds = held;
        self.cover(bounds);
    }
}

pub(super) fn joined(a: Rect, b: Rect) -> Rect {
    let (a_far, b_far) = (far_corner(a), far_corner(b));
    rect_between(
        Vec2::new(a.origin.x.min(b.origin.x), a.origin.y.min(b.origin.y)),
        Vec2::new(a_far.x.max(b_far.x), a_far.y.max(b_far.y)),
    )
}

pub(super) fn clip_to(outline: &Outline, map: &Affine2) -> Option<PaintCmd> {
    let level = map.x.y == 0.0 && map.y.x == 0.0;
    let square = matches!(outline, Outline::Box { radius, .. } if *radius <= 0.0);
    let kind = if level && square {
        ClipKind::Rect(layout_rect(outline.mapped_bounds(map)?))
    } else {
        ClipKind::Path(path_of(outline, map)?)
    };
    Some(PaintCmd::PushClip(ClipSpec { kind }))
}

pub(super) fn push_transform(map: &Affine2) -> PaintCmd {
    PaintCmd::PushTransform(TransformSpec {
        origin: LayoutPoint::zero(),
        transform: LayoutTransform::new(
            map.x.x,
            map.x.y,
            0.0,
            0.0,
            map.y.x,
            map.y.y,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
            0.0,
            map.translate.x,
            map.translate.y,
            0.0,
            1.0,
        ),
        kind: TransformKind::Standard,
    })
}

fn stroke(points: &[Vec2], color: ColorF, width: f32) -> Option<PaintCmd> {
    let finite = points.iter().all(|p| p.x.is_finite() && p.y.is_finite());
    if points.len() < 2 || !finite {
        return None;
    }
    let bounds = grown(crate::links::path_bounds(points)?, width * 0.5);
    let mut commands = Vec::with_capacity(points.len());
    commands.push(PathCommand::MoveTo(point(points[0])));
    commands.extend(points[1..].iter().map(|&p| PathCommand::LineTo(point(p))));
    Some(PaintCmd::DrawStroke(StrokeItem {
        placement: CommonPlacement::new(layout_rect(bounds)),
        path: PathData { commands },
        color,
        width,
        cap: StrokeCap::Round,
        join: StrokeJoin::Round,
        dash: None,
    }))
}

fn point(p: Vec2) -> LayoutPoint {
    LayoutPoint::new(p.x, p.y)
}

pub fn layout_rect(rect: Rect) -> LayoutRect {
    LayoutRect::new(point(rect.origin), point(far_corner(rect)))
}

/// An outline as a closed path, mapped to the screen. `None` for an outline that covers
/// nothing and for a wide path, which is a stroke.
pub fn path_of(outline: &Outline, map: &Affine2) -> Option<PathData> {
    outline.bounds()?;
    let polygon = |points: &mut dyn Iterator<Item = Vec2>| {
        let mut commands: Vec<PathCommand> = points
            .map(|p| PathCommand::LineTo(point(map.apply(p))))
            .collect();
        if let Some(PathCommand::LineTo(first)) = commands.first().copied() {
            commands[0] = PathCommand::MoveTo(first);
        }
        commands.push(PathCommand::Close);
        PathData { commands }
    };
    match outline {
        Outline::Nothing => None,
        Outline::Unit { points, size } => Some(polygon(
            &mut points
                .iter()
                .map(|&(x, y)| Vec2::new(x * size.w, y * size.h)),
        )),
        Outline::Shape(shape) => match shape.as_ref() {
            Footprint::Polygon { points } => Some(polygon(&mut points.iter().copied())),
            _ => None,
        },
        Outline::Box { size, radius } => {
            let half = Vec2::new(size.w * 0.5, size.h * 0.5);
            if *radius <= 0.0 {
                let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
                return Some(polygon(
                    &mut corners
                        .into_iter()
                        .map(|(x, y)| Vec2::new(x * half.x, y * half.y)),
                ));
            }
            Some(rounded(half, Vec2::new(*radius, *radius), map))
        },
        Outline::Ellipse { size } => {
            let half = Vec2::new(size.w * 0.5, size.h * 0.5);
            Some(rounded(half, half, map))
        },
    }
}

/// A box whose corners are quarter ellipses of the given radii.
fn rounded(half: Vec2, radius: Vec2, map: &Affine2) -> PathData {
    let at = |x: f32, y: f32| point(map.apply(Vec2::new(x, y)));
    let mut commands = Vec::with_capacity(10);
    // Each corner: its signs, and whether it is entered along the vertical side.
    let corners = [
        (1.0, -1.0, false),
        (1.0, 1.0, true),
        (-1.0, 1.0, false),
        (-1.0, -1.0, true),
    ];
    for (index, (sx, sy, upright)) in corners.into_iter().enumerate() {
        let (cx, cy) = (sx * (half.x - radius.x), sy * (half.y - radius.y));
        let (side, end) = (Vec2::new(sx * half.x, cy), Vec2::new(cx, sy * half.y));
        let bend_side = at(side.x, cy + sy * radius.y * QUARTER);
        let bend_end = at(cx + sx * radius.x * QUARTER, end.y);
        let (from, control1, control2, to) = if upright {
            (side, bend_side, bend_end, end)
        } else {
            (end, bend_end, bend_side, side)
        };
        let from = at(from.x, from.y);
        commands.push(if index == 0 {
            PathCommand::MoveTo(from)
        } else {
            PathCommand::LineTo(from)
        });
        commands.push(PathCommand::CurveTo {
            control1,
            control2,
            to: at(to.x, to.y),
        });
    }
    commands.push(PathCommand::Close);
    PathData { commands }
}
