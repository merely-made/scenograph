use sceno::{Rect, Size2, Vec2};

/// The length of a step. A square root is exact everywhere, and the usual `hypot` is not: it
/// comes from each platform's own library, and a web view then differs from a native one.
pub fn length_of(x: f32, y: f32) -> f32 {
    let (x, y) = (f64::from(x), f64::from(y));
    (x * x + y * y).sqrt() as f32
}

/// The rectangle with these two corners, in either order.
pub fn rect_between(a: Vec2, b: Vec2) -> Rect {
    let low = Vec2::new(a.x.min(b.x), a.y.min(b.y));
    Rect::new(low, Size2::new((a.x - b.x).abs(), (a.y - b.y).abs()))
}

pub fn rect_centred(centre: Vec2, size: Size2) -> Rect {
    Rect::new(
        Vec2::new(centre.x - size.w * 0.5, centre.y - size.h * 0.5),
        size,
    )
}

pub fn centre_of(rect: Rect) -> Vec2 {
    Vec2::new(
        rect.origin.x + rect.size.w * 0.5,
        rect.origin.y + rect.size.h * 0.5,
    )
}

/// The far corner.
pub fn far_corner(rect: Rect) -> Vec2 {
    Vec2::new(rect.origin.x + rect.size.w, rect.origin.y + rect.size.h)
}

pub fn rect_is_finite(rect: Rect) -> bool {
    let far = far_corner(rect);
    rect.origin.x.is_finite() && rect.origin.y.is_finite() && far.x.is_finite() && far.y.is_finite()
}

pub fn rect_contains(rect: Rect, p: Vec2) -> bool {
    let far = far_corner(rect);
    p.x >= rect.origin.x && p.y >= rect.origin.y && p.x <= far.x && p.y <= far.y
}

/// Whether two rectangles come within `gap` of each other. Touching edges do not count.
pub fn rects_meet(a: Rect, b: Rect, gap: f32) -> bool {
    let (a_far, b_far) = (far_corner(a), far_corner(b));
    a.origin.x < b_far.x + gap
        && b.origin.x < a_far.x + gap
        && a.origin.y < b_far.y + gap
        && b.origin.y < a_far.y + gap
}

/// Grows a rectangle by `by` on every side.
pub fn grown(rect: Rect, by: f32) -> Rect {
    Rect::new(
        Vec2::new(rect.origin.x - by, rect.origin.y - by),
        Size2::new(rect.size.w + by * 2.0, rect.size.h + by * 2.0),
    )
}
