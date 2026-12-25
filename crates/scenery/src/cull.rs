//! Which items a view of a given size has to deal with, and which of them come first.

use std::cmp::Ordering;

use sceno::{Rect, Size2, Vec2};

use crate::geometry::{centre_of, grown, rects_meet};

/// Whether screen bounds come within `reach` of a view. The reach leaves room for a ring or
/// a shadow painted outside the body.
pub fn in_view(bounds: Rect, view: Size2, reach: f32) -> bool {
    let whole = grown(Rect::new(Vec2::ZERO, view), reach.max(0.0));
    let flat = bounds.size.w <= 0.0 || bounds.size.h <= 0.0;
    rects_meet(bounds, whole, if flat { f32::EPSILON } else { 0.0 })
}

/// Squared distance of a body's middle from the middle of the view.
pub fn from_middle(bounds: Rect, view: Size2) -> f32 {
    let centre = centre_of(bounds);
    let (dx, dy) = (centre.x - view.w * 0.5, centre.y - view.h * 0.5);
    dx * dx + dy * dy
}

/// Keeps the first `count` items under `order`, in that order, without sorting the rest.
pub fn keep_first<T>(items: &mut Vec<T>, count: usize, order: impl Fn(&T, &T) -> Ordering) {
    if count == 0 {
        items.clear();
        return;
    }
    if items.len() > count {
        items.select_nth_unstable_by(count - 1, &order);
        items.truncate(count);
    }
    items.sort_unstable_by(order);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_in_reach_of_the_edge_is_in_view() {
        let view = Size2::new(100.0, 50.0);
        let at = |x, y| Rect::new(Vec2::new(x, y), Size2::new(10.0, 10.0));
        assert!(in_view(at(-5.0, 0.0), view, 0.0));
        assert!(!in_view(at(-15.0, 0.0), view, 0.0));
        assert!(in_view(at(-15.0, 0.0), view, 8.0));
        assert!(!in_view(at(0.0, 60.0), view, 8.0));
        let point = Rect::new(Vec2::ZERO, Size2::default());
        assert!(in_view(point, view, 0.0));
    }

    #[test]
    fn keeping_the_first_matches_a_full_sort() {
        let mut items = vec![9, 3, 7, 1, 8, 2, 2];
        keep_first(&mut items, 4, Ord::cmp);
        assert_eq!(items, [1, 2, 2, 3]);
        keep_first(&mut items, 0, Ord::cmp);
        assert!(items.is_empty());
    }
}
