use std::convert::Infallible;

use sceno::{InstanceId, Vec2};
use scenotime::RelationId;

use super::heights::HeightGrid;
use super::{
    Abilities, Card, GroundSource, Line, ScreenPoint, SpatialHit, SpatialProjector,
    SpatialRenderer, SpatialView,
};
use crate::geometry::{far_corner, length_of};

/// How much nearer ground has to be to cover a card, so that a card is not cut by the very
/// ground it stands on.
const LEVEL: f32 = 1e-3;

/// A renderer that needs no graphics device. It draws which thing shows at each pixel by
/// filling faces against a depth buffer, and answers picks by following a line into the
/// scene. The two share only the projection, so tests can hold one against the other.
#[derive(Clone, Debug, Default)]
pub struct HeightField {
    ground: HeightGrid,
    cards: Vec<Card>,
    projector: Option<SpatialProjector>,
}

/// What shows at a pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cover {
    #[default]
    Sky,
    /// A cell of ground, across and down.
    Ground(u32, u32),
    Card(InstanceId),
    Line(RelationId),
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeightPicture {
    pub width: u32,
    pub height: u32,
    /// Row by row.
    pub covers: Vec<Cover>,
}

impl HeightPicture {
    pub fn at(&self, x: u32, y: u32) -> Cover {
        if x >= self.width || y >= self.height {
            return Cover::Sky;
        }
        self.covers[(y * self.width + x) as usize]
    }
}

impl HeightField {
    pub fn ground(&self) -> &HeightGrid {
        &self.ground
    }

    /// How high the ground is under a card.
    fn under(&self, card: &Card) -> f32 {
        self.ground.height(card.ground).unwrap_or(0.0)
    }

    fn tops(&self) -> impl Iterator<Item = f32> {
        self.ground
            .columns
            .iter()
            .flatten()
            .map(|column| column.height)
    }

    /// The depth that outer walls go down to.
    fn floor(&self) -> Option<f32> {
        let lowest = self.tops().fold(f32::INFINITY, f32::min);
        lowest.is_finite().then_some(lowest - self.ground.cell)
    }

    /// The nearest ground on the line into the scene at a screen point, with its nearness.
    /// Walks the cells one at a time, going away from the viewer.
    fn ground_at(&self, projector: &SpatialProjector, at: Vec2) -> Option<(SpatialHit, f32)> {
        let floor = self.floor()?;
        let highest = self.tops().fold(f32::NEG_INFINITY, f32::max);
        // The point at a nearness of zero, and a step of one toward the viewer.
        let start = projector.point_at(at, 0.0).map(f64::from);
        let toward = projector.point_at(at, 1.0).map(f64::from);
        let step = [0, 1, 2].map(|axis: usize| toward[axis] - start[axis]);
        if step[2] <= 0.0 {
            return None;
        }
        let mut near = (f64::from(highest) - start[2]) / step[2];
        let end = (f64::from(floor) - start[2]) / step[2];
        let cell = f64::from(self.ground.cell);
        let corner = [self.ground.origin.x, self.ground.origin.y].map(f64::from);
        let mut index = [0, 1].map(|axis: usize| {
            let place = (start[axis] + step[axis] * near - corner[axis]) / cell;
            // On an edge the cell further away is the one entered.
            place.floor() as i64 - i64::from(step[axis] > 0.0 && place.fract() == 0.0)
        });
        loop {
            // The nearness at which the line leaves this cell by each side.
            let leave = [0, 1].map(|axis: usize| {
                if step[axis] == 0.0 {
                    return f64::NEG_INFINITY;
                }
                let side = index[axis] + i64::from(step[axis] < 0.0);
                (side as f64 * cell + corner[axis] - start[axis]) / step[axis]
            });
            let exit = leave[0].max(leave[1]).max(end);
            if let Some(column) = self.ground.at(index[0], index[1]) {
                let top = (f64::from(column.height) - start[2]) / step[2];
                if top >= exit {
                    let hit = near.min(top);
                    let at = [0, 1, 2].map(|axis: usize| (start[axis] + step[axis] * hit) as f32);
                    let material = column.material;
                    return Some((SpatialHit::Ground { at, material }, hit as f32));
                }
            }
            if exit <= end {
                return None;
            }
            let axis = usize::from(leave[1] > leave[0]);
            index[axis] += if step[axis] > 0.0 { -1 } else { 1 };
            near = exit;
        }
    }

    fn draw_ground(&self, projector: &SpatialProjector, canvas: &mut Canvas) {
        let Some(floor) = self.floor() else { return };
        let (across, down) = self.ground.size();
        let cell = self.ground.cell;
        let origin = self.ground.origin;
        for index in 0..across * down {
            let (column, row) = (index % across, index / across);
            let Some(top) = self.ground.column(column, row).map(|it| it.height) else {
                continue;
            };
            let (x0, y0) = (
                origin.x + column as f32 * cell,
                origin.y + row as f32 * cell,
            );
            let corners =
                [(0.0, 0.0), (cell, 0.0), (cell, cell), (0.0, cell)].map(|(x, y)| (x0 + x, y0 + y));
            let cover = Cover::Ground(column, row);
            canvas.face(projector, corners.map(|(x, y)| [x, y, top]), cover);
            for side in 0..4 {
                let (a, b) = (corners[side], corners[(side + 1) % 4]);
                let wall = [(a, top), (b, top), (b, floor), (a, floor)]
                    .map(|((x, y), height)| [x, y, height]);
                canvas.face(projector, wall, cover);
            }
        }
    }

    fn draw_card(&self, projector: &SpatialProjector, card: &Card, canvas: &mut Canvas) {
        let ground = self.under(card);
        let near = projector.project(card.foot(ground)).near;
        let placed = card.placed(projector, ground);
        if let Some((inverse, bounds)) = placed.inverse().zip(card.body.mapped_bounds(&placed)) {
            let corners = (bounds.origin, far_corner(bounds));
            canvas.fill(corners, Cover::Card(card.instance), |at| {
                card.body.contains(inverse.apply(at)).then_some(near)
            });
        }
    }
}

impl SpatialRenderer for HeightField {
    type Picture = HeightPicture;
    type Error = Infallible;

    fn abilities(&self) -> Abilities {
        Abilities {
            free_orbit: true,
            ..Abilities::default()
        }
    }

    fn set_ground(&mut self, ground: &dyn GroundSource) {
        self.ground = HeightGrid::of(ground);
    }

    fn frame(
        &mut self,
        view: &SpatialView,
        cards: &[Card],
        lines: &[Line],
    ) -> Result<HeightPicture, Infallible> {
        self.cards = cards.to_vec();
        self.projector = SpatialProjector::new(&view.camera);
        let mut canvas = Canvas::new(view.size.w as u32, view.size.h as u32);
        if let Some(projector) = &self.projector {
            self.draw_ground(projector, &mut canvas);
            for line in lines {
                canvas.line(projector, line);
            }
            for card in &self.cards {
                self.draw_card(projector, card, &mut canvas);
            }
        }
        Ok(canvas.picture)
    }

    fn project(&self, at: [f32; 3]) -> Option<ScreenPoint> {
        Some(self.projector?.project(at))
    }

    fn pick(&self, at: Vec2) -> Option<SpatialHit> {
        let projector = self.projector?;
        let ground = self.ground_at(&projector, at);
        let mut best = ground;
        for card in &self.cards {
            let under = self.under(card);
            let near = projector.project(card.foot(under)).near;
            let inside = card
                .placed(&projector, under)
                .inverse()
                .is_some_and(|inverse| card.body.contains(inverse.apply(at)));
            if inside && best.is_none_or(|(_, over)| near + LEVEL >= over) {
                best = Some((SpatialHit::Card(card.instance), near));
            }
        }
        best.map(|(hit, _)| hit)
    }
}

struct Canvas {
    picture: HeightPicture,
    near: Vec<f32>,
}

impl Canvas {
    fn new(width: u32, height: u32) -> Self {
        let count = (width * height) as usize;
        Self {
            picture: HeightPicture {
                width,
                height,
                covers: vec![Cover::Sky; count],
            },
            near: vec![f32::NEG_INFINITY; count],
        }
    }

    /// Covers the pixels between two corners whose middle `near` answers for, where nothing
    /// nearer is. Cards and lines come after the ground and win a tie with it.
    fn fill(
        &mut self,
        (low, high): (Vec2, Vec2),
        cover: Cover,
        near: impl Fn(Vec2) -> Option<f32>,
    ) {
        let (width, height) = (self.picture.width, self.picture.height);
        let margin = if matches!(cover, Cover::Ground(..)) {
            0.0
        } else {
            LEVEL
        };
        let first = |at: f32| (at - 0.5).ceil().max(0.0) as u32;
        let last = |at: f32, count: u32| ((at + 0.5).floor().max(0.0) as u32).min(count);
        for y in first(low.y)..last(high.y, height) {
            for x in first(low.x)..last(high.x, width) {
                let Some(at) = near(Vec2::new(x as f32 + 0.5, y as f32 + 0.5)) else {
                    continue;
                };
                let index = (y * width + x) as usize;
                if at + margin >= self.near[index] {
                    self.near[index] = at;
                    self.picture.covers[index] = cover;
                }
            }
        }
    }

    /// Fills a flat face whose corners make a parallelogram.
    fn face(&mut self, projector: &SpatialProjector, corners: [[f32; 3]; 4], cover: Cover) {
        let points = corners.map(|corner| projector.project(corner));
        let (a, b, d) = (points[0], points[1], points[3]);
        let edge = |to: ScreenPoint| {
            (
                f64::from(to.at.x - a.at.x),
                f64::from(to.at.y - a.at.y),
                f64::from(to.near - a.near),
            )
        };
        let (u, v) = (edge(b), edge(d));
        let area = u.0 * v.1 - u.1 * v.0;
        if area.abs() < 1e-9 {
            return;
        }
        let ends = |pick: fn(f32, f32) -> f32| {
            points.iter().fold(a.at, |end, p| {
                Vec2::new(pick(end.x, p.at.x), pick(end.y, p.at.y))
            })
        };
        self.fill((ends(f32::min), ends(f32::max)), cover, |at| {
            let (x, y) = (f64::from(at.x - a.at.x), f64::from(at.y - a.at.y));
            let (s, t) = ((x * v.1 - y * v.0) / area, (u.0 * y - u.1 * x) / area);
            let inside = (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t);
            inside.then(|| (f64::from(a.near) + s * u.2 + t * v.2) as f32)
        });
    }

    fn line(&mut self, projector: &SpatialProjector, line: &Line) {
        let (a, b) = (projector.project(line.from), projector.project(line.to));
        let along = Vec2::new(b.at.x - a.at.x, b.at.y - a.at.y);
        let length = length_of(along.x, along.y).max(f32::EPSILON);
        let reach = line.width * 0.5;
        let low = Vec2::new(a.at.x.min(b.at.x) - reach, a.at.y.min(b.at.y) - reach);
        let high = Vec2::new(a.at.x.max(b.at.x) + reach, a.at.y.max(b.at.y) + reach);
        self.fill((low, high), Cover::Line(line.relation), |at| {
            let from = Vec2::new(at.x - a.at.x, at.y - a.at.y);
            let share = (from.x * along.x + from.y * along.y) / (length * length);
            let aside = (from.x * along.y - from.y * along.x).abs() / length;
            ((0.0..=1.0).contains(&share) && aside <= reach)
                .then_some(a.near + (b.near - a.near) * share)
        });
    }
}
