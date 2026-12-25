//! What a point on screen lands on, and how the keyboard moves from one thing to the next.

use sceno::{InstanceId, Rect, Vec2};
use scenotime::{FoldId, RegionId, RelationId};
use serde::{Deserialize, Serialize};

use crate::geometry::{ItemGeometry, centre_of, far_corner, length_of, rect_contains, rects_meet};
use crate::refs::{FrameStamp, ItemRef, StaleFrame, Target};
use crate::view::{GroundPart, SceneView};

/// When a marquee takes an item in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Within {
    /// Once it reaches the item's middle.
    #[default]
    Middle,
    /// Once it touches the item's bounds.
    Touching,
    /// Once it holds all of them.
    Whole,
}

/// The kinds of thing a click can land on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HitKind {
    /// A fold's summary, or the badge on the member standing in for it.
    Fold,
    /// A link from an item to itself, which runs close around the item.
    Loop,
    Item,
    Link,
    Region,
}

impl HitKind {
    /// The order a click tries them in.
    pub const USUAL: [Self; 5] = [Self::Fold, Self::Loop, Self::Item, Self::Link, Self::Region];
}

impl SceneView {
    /// What lies at a screen point, trying each kind in turn. The stamp says which frame the
    /// point was read from.
    ///
    /// # Errors
    ///
    /// [`StaleFrame`] when another frame is on screen by now.
    pub fn pick(
        &self,
        stamp: FrameStamp,
        at: Vec2,
        kinds: &[HitKind],
    ) -> Result<Target, StaleFrame> {
        if stamp != self.stamp() {
            return Err(StaleFrame {
                given: stamp,
                current: self.stamp(),
            });
        }
        Ok(self.target_at(at, kinds))
    }

    /// [`pick`](Self::pick) for a point known to belong to the frame on screen.
    pub fn target_at(&self, at: Vec2, kinds: &[HitKind]) -> Target {
        let hit = kinds.iter().find_map(|kind| match kind {
            HitKind::Fold => self.fold_at(at).map(|id| Target::Fold(self.reference(id))),
            HitKind::Loop => self
                .link_where(at, |looped| looped)
                .map(|id| Target::Link(self.reference(id))),
            HitKind::Item => self.item_at(at).map(|id| Target::Item(self.reference(id))),
            HitKind::Link => self
                .link_where(at, |looped| !looped)
                .map(|id| Target::Link(self.reference(id))),
            HitKind::Region => self
                .region_at(at)
                .map(|id| Target::Region(self.reference(id))),
        });
        hit.unwrap_or_else(|| {
            Target::Ground(
                self.projector()
                    .map_or(Vec2::ZERO, |projector| projector.to_world(at)),
            )
        })
    }

    /// The topmost item whose clickable outline covers a point.
    pub fn item_at(&self, at: Vec2) -> Option<InstanceId> {
        let reach = self.settings().least_reach;
        self.items()
            .rev()
            .find(|item| item.hits(at, reach))
            .map(|item| item.instance)
    }

    pub fn fold_at(&self, at: Vec2) -> Option<FoldId> {
        let near = |centre: Vec2, reach: f32| length_of(at.x - centre.x, at.y - centre.y) <= reach;
        let badge = self.settings().fold_reach;
        self.folds()
            .iter()
            .rev()
            .find(|fold| {
                near(fold.badge, badge)
                    || (fold.stand_in.is_none() && near(fold.centre, fold.radius))
            })
            .map(|fold| fold.fold)
    }

    /// The nearest link within reach of a point.
    pub fn link_at(&self, at: Vec2) -> Option<RelationId> {
        self.link_where(at, |_| true)
    }

    fn link_where(&self, at: Vec2, wanted: impl Fn(bool) -> bool) -> Option<RelationId> {
        let reach = self.settings().link_reach;
        self.links()
            .iter()
            .filter(|link| wanted(link.is_loop()))
            .map(|link| (link.distance_to(at), link.relation))
            .filter(|(distance, _)| *distance <= reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, relation)| relation)
            .or_else(|| wanted(false).then(|| self.cell_at(at)).flatten())
    }

    fn cell_at(&self, at: Vec2) -> Option<RelationId> {
        self.ground_at(at, |part| match part {
            GroundPart::Cell(id) => Some(id),
            _ => None,
        })
    }

    pub fn region_at(&self, at: Vec2) -> Option<RegionId> {
        self.ground_at(at, |part| match part {
            GroundPart::Region(id) => Some(id),
            _ => None,
        })
    }

    fn ground_at<T>(&self, at: Vec2, wanted: impl Fn(GroundPart) -> Option<T>) -> Option<T> {
        self.ground_shapes().iter().rev().find_map(|shape| {
            let part = wanted(shape.part)?;
            let inside = rect_contains(shape.bounds, at)
                && shape.outline.contains(shape.to_screen.inverse()?.apply(at));
            inside.then_some(part)
        })
    }

    /// Items a screen rectangle takes in, back to front.
    pub fn items_within(&self, rect: Rect, rule: Within) -> Vec<InstanceId> {
        self.items()
            .filter(|item| match rule {
                Within::Middle => rect_contains(rect, item.centre()),
                Within::Touching => rects_meet(item.bounds, rect, f32::EPSILON),
                Within::Whole => {
                    rect_contains(rect, item.bounds.origin)
                        && rect_contains(rect, far_corner(item.bounds))
                },
            })
            .map(|item| item.instance)
            .collect()
    }

    /// Links that pass through a screen rectangle.
    pub fn links_within(&self, rect: Rect) -> Vec<RelationId> {
        self.links()
            .iter()
            .filter(|link| link.meets(rect))
            .map(|link| link.relation)
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// How far `to` lies ahead of `from`, and how far aside.
    fn split(self, from: Vec2, to: Vec2) -> (f32, f32) {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        match self {
            Self::Up => (-dy, dx.abs()),
            Self::Down => (dy, dx.abs()),
            Self::Left => (-dx, dy.abs()),
            Self::Right => (dx, dy.abs()),
        }
    }
}

/// A stop for the keyboard or a screen reader. Its bounds are the ones that were painted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SemanticItem {
    pub target: Target,
    pub key: u64,
    pub bounds: Rect,
}

impl SceneView {
    /// Every item and fold summary, in reading order: rows from the top, each from the left.
    /// Items off screen are included, so that the keyboard can reach them.
    pub fn semantics(&self) -> Vec<SemanticItem> {
        let badge = self.settings().fold_reach;
        let items = self.items().map(|item| {
            let target = Target::Item(self.reference(item.instance));
            (target, item.bounds)
        });
        let folds = self
            .folds()
            .iter()
            .map(|fold| (Target::Fold(self.reference(fold.fold)), fold.bounds(badge)));
        let mut stops: Vec<SemanticItem> = items
            .chain(folds)
            .filter_map(|(target, bounds)| {
                Some(SemanticItem {
                    target,
                    key: target.access_key()?,
                    bounds,
                })
            })
            .collect();
        reading_order(&mut stops);
        stops
    }

    /// The nearest item in a direction. From nothing, the item nearest the middle of the view.
    pub fn item_toward(&self, from: Option<ItemRef>, direction: Direction) -> Option<ItemRef> {
        let start = from
            .and_then(|from| self.resolve(from))
            .and_then(|instance| self.item(instance));
        let Some(start) = start else {
            let middle = Vec2::new(self.size().w * 0.5, self.size().h * 0.5);
            return self
                .nearest_by(|item| {
                    let at = centre_of(item.bounds);
                    Some(length_of(at.x - middle.x, at.y - middle.y))
                })
                .map(|instance| self.reference(instance));
        };
        let origin = centre_of(start.bounds);
        let ahead = |item: &ItemGeometry, cone: bool| {
            if item.instance == start.instance {
                return None;
            }
            let (ahead, aside) = direction.split(origin, centre_of(item.bounds));
            let inside = ahead > 0.0 && (!cone || aside <= ahead);
            inside.then_some(ahead + aside * 2.0)
        };
        self.nearest_by(|item| ahead(item, true))
            .or_else(|| self.nearest_by(|item| ahead(item, false)))
            .map(|instance| self.reference(instance))
    }

    fn nearest_by(&self, cost: impl Fn(&ItemGeometry) -> Option<f32>) -> Option<InstanceId> {
        self.items()
            .filter_map(|item| Some((cost(item)?, item.instance)))
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.0.cmp(&b.1.0)))
            .map(|(_, instance)| instance)
    }

    /// The next stop in reading order, or the one before, going round at the ends. This
    /// reaches everything the arrows might pass by.
    pub fn next_stop(&self, from: Option<Target>, back: bool) -> Option<Target> {
        let stops = self.semantics();
        let at = from.and_then(|from| stops.iter().position(|stop| stop.target == from));
        let index = match (at, back) {
            (None, false) => 0,
            (None, true) => stops.len().checked_sub(1)?,
            (Some(at), false) => (at + 1) % stops.len(),
            (Some(at), true) => (at + stops.len() - 1) % stops.len(),
        };
        stops.get(index).map(|stop| stop.target)
    }
}

/// Sorts stops into rows. A stop joins the row above it while its middle is higher than the
/// bottom of the row's first stop.
fn reading_order(stops: &mut [SemanticItem]) {
    let top = |stop: &SemanticItem| stop.bounds.origin.y;
    let left = |stop: &SemanticItem| stop.bounds.origin.x;
    stops.sort_unstable_by(|a, b| top(a).total_cmp(&top(b)).then(a.key.cmp(&b.key)));
    let mut start = 0;
    while start < stops.len() {
        let bottom = top(&stops[start]) + stops[start].bounds.size.h;
        let length = stops[start..]
            .iter()
            .skip(1)
            .take_while(|stop| centre_of(stop.bounds).y < bottom)
            .count()
            + 1;
        stops[start..start + length]
            .sort_unstable_by(|a, b| left(a).total_cmp(&left(b)).then(a.key.cmp(&b.key)));
        start += length;
    }
}

#[cfg(test)]
#[path = "hit_tests.rs"]
mod tests;
