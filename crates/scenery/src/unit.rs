//! The two independent axes used by fractional scene leaves. The scene is
//! stretched into leaf pixels once; pan and zoom then use the ordinary camera.
use crate::geometry::{centre_of, placed_in_world};
use crate::{Affine2, Camera};
use sceno::{InstanceId, Rect, Scene, Size2, Vec2};

/// An item's own units in the world, with its entire parent chain composed.
pub fn world_map(scene: &Scene, id: InstanceId) -> Option<Affine2> {
    let item = scene.items.get(id.0 as usize)?;
    let map = placed_in_world(&scene.to_world(item.space)?, &item.transform);
    map.is_usable().then_some(map)
}

/// Centre of the painted footprint, not necessarily its local origin.
pub fn world_centre(scene: &Scene, id: InstanceId) -> Option<Vec2> {
    let map = world_map(scene, id)?;
    let local = scene.items[id.0 as usize]
        .footprint
        .bounds()
        .map_or(Vec2::ZERO, centre_of);
    Some(map.apply(local))
}

/// Coordinates relative to a rectangle. An axis of zero length is centred.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitFrame {
    bounds: Rect,
    inset: f32,
}

impl UnitFrame {
    pub fn new(bounds: Rect, inset: f32) -> Self {
        let inset = if (0.0..0.5).contains(&inset) {
            inset
        } else {
            0.0
        };
        Self { bounds, inset }
    }

    /// The least span extends each axis from its low end.
    pub fn enclosing(
        points: impl IntoIterator<Item = Vec2>,
        least_span: Size2,
        inset: f32,
    ) -> Option<Self> {
        let mut low = Vec2::new(f32::INFINITY, f32::INFINITY);
        let mut high = Vec2::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
        for at in points
            .into_iter()
            .filter(|p| p.x.is_finite() && p.y.is_finite())
        {
            low.x = low.x.min(at.x);
            low.y = low.y.min(at.y);
            high.x = high.x.max(at.x);
            high.y = high.y.max(at.y);
        }
        let span = Size2::new(
            (high.x - low.x).max(least_span.w),
            (high.y - low.y).max(least_span.h),
        );
        low.x
            .is_finite()
            .then(|| Self::new(Rect::new(low, span), inset))
    }

    pub fn project(&self, at: Vec2) -> Vec2 {
        let axis = |value: f32, low: f32, span: f32| {
            if span <= f32::EPSILON || !span.is_finite() || !value.is_finite() || !low.is_finite() {
                return 0.5;
            }
            self.inset + (value - low) / span * (1.0 - 2.0 * self.inset)
        };
        let Rect { origin, size } = self.bounds;
        Vec2::new(axis(at.x, origin.x, size.w), axis(at.y, origin.y, size.h))
    }

    pub fn unproject(&self, at: Vec2) -> Vec2 {
        let axis = |value: f32, low: f32, span: f32| {
            low + (value - self.inset) / (1.0 - 2.0 * self.inset) * span
        };
        let Rect { origin, size } = self.bounds;
        Vec2::new(axis(at.x, origin.x, size.w), axis(at.y, origin.y, size.h))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaf {
    pub inner: Size2,
    pub inset: f32,
}

impl Leaf {
    /// Leaf coordinates in pixels before the camera moves.
    pub fn pixels(self, unit: Vec2) -> Vec2 {
        Vec2::new(unit.x * self.inner.w, unit.y * self.inner.h)
    }

    pub fn camera(self, pan: Vec2, zoom: f32) -> Camera {
        let offset = self.pixels(Vec2::new(
            0.5 - 0.5 * zoom + pan.x,
            0.5 - 0.5 * zoom + pan.y,
        ));
        Camera::flat(
            Vec2::new(self.inset + offset.x, self.inset + offset.y),
            zoom,
        )
    }

    pub fn pan_of(self, camera: Camera) -> Vec2 {
        let axis = |value: f32, span: f32| {
            if span > 0.0 {
                (value - self.inset) / span - 0.5 + 0.5 * camera.zoom
            } else {
                0.0
            }
        };
        Vec2::new(
            axis(camera.offset.x, self.inner.w),
            axis(camera.offset.y, self.inner.h),
        )
    }

    pub fn unit_at(self, camera: Camera, at: Vec2) -> Vec2 {
        let p = camera.to_world(at);
        let axis = |v: f32, span: f32| if span > 0.0 { v / span } else { 0.5 };
        Vec2::new(axis(p.x, self.inner.w), axis(p.y, self.inner.h))
    }
}

/// A measured circular target in leaf pixels. Radii may differ per occurrence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Disc {
    pub centre: Vec2,
    pub radius: f32,
}

/// Part coincident targets in stable input order. This works in the two-axis
/// leaf, not scene space: changing the viewport changes available clearance.
/// The inset constrains centres. An overfull leaf may still have overlaps
/// after the caller's pass budget runs out.
pub fn part_discs(discs: &mut [Disc], size: Size2, inset: f32, passes: usize) {
    let inset = if inset.is_finite() {
        inset.clamp(0., 0.5)
    } else {
        0.
    };
    const GOLDEN_ANGLE: f32 = 2.399_963;
    let (left, right) = (size.w * inset, size.w * (1.0 - inset));
    let (top, bottom) = (size.h * inset, size.h * (1.0 - inset));
    let inside = |disc: &mut Disc| {
        disc.centre.x = disc.centre.x.clamp(left, right.max(left));
        disc.centre.y = disc.centre.y.clamp(top, bottom.max(top));
    };
    for _ in 0..passes {
        let mut moved = false;
        for i in 0..discs.len() {
            for j in (i + 1)..discs.len() {
                let (dx, dy) = (
                    discs[j].centre.x - discs[i].centre.x,
                    discs[j].centre.y - discs[i].centre.y,
                );
                let distance = (dx * dx + dy * dy).sqrt();
                let separation = discs[i].radius.max(0.) + discs[j].radius.max(0.);
                if distance >= separation {
                    continue;
                }
                let (ux, uy) = if distance > 0.01 {
                    (dx / distance, dy / distance)
                } else {
                    let angle = j as f32 * GOLDEN_ANGLE;
                    (angle.cos(), angle.sin())
                };
                let push = (separation - distance) / 2.0 + 0.25;
                discs[i].centre.x -= ux * push;
                discs[i].centre.y -= uy * push;
                discs[j].centre.x += ux * push;
                discs[j].centre.y += uy * push;
                inside(&mut discs[i]);
                inside(&mut discs[j]);
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    for point in discs {
        inside(point);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_off_centre_mark_uses_both_scales_and_the_entire_space_chain() {
        use sceno::{Footprint, ProjectedItem, Representation, SourceRef, Transform2};
        let mut scene = Scene::new();
        let parent = scene.push_space(Scene::WORLD, Transform2::translation(100., 50.), None);
        let space = scene.push_space(
            parent,
            Transform2 {
                scale: 2.,
                ..Transform2::translation(7., 9.)
            },
            None,
        );
        let source = scene.intern_source(SourceRef::new("leaf", "mark"));
        scene.items.push(ProjectedItem {
            source,
            space,
            transform: Transform2 {
                scale: 3.,
                ..Transform2::translation(10., 20.)
            },
            footprint: Footprint::Polygon {
                points: vec![Vec2::ZERO, Vec2::new(4., 0.), Vec2::new(0., 2.)],
            },
            representation: Representation::Card,
            layer: 0,
            visible: true,
            hit: None,
            channels: vec![],
        });
        assert_eq!(
            world_centre(&scene, InstanceId(0)),
            Some(Vec2::new(139., 105.))
        );
        scene.items[0].transform.scale = 0.;
        assert!(world_centre(&scene, InstanceId(0)).is_none());
        assert!(world_centre(&scene, InstanceId(1)).is_none());
    }

    #[test]
    fn two_independent_axes_round_trip_through_a_panned_zoom() {
        let frame = UnitFrame::enclosing(
            [Vec2::new(-20., 10.), Vec2::new(190., 60.)],
            Size2::new(100., 100.),
            0.1,
        )
        .unwrap();
        let leaf = Leaf {
            inner: Size2::new(913., 211.),
            inset: 12.,
        };
        let pan = Vec2::new(-0.12, 0.43);
        let mut camera = leaf.camera(pan, 1.1);
        let at = Vec2::new(140., 34.);
        let screen = camera.to_screen(leaf.pixels(frame.project(at)));
        camera.zoom_about(screen, 2.3);
        let rebuilt = leaf.camera(leaf.pan_of(camera), camera.zoom);
        let back = frame.unproject(leaf.unit_at(rebuilt, screen));
        assert!((back.x - at.x).abs() < 0.001 && (back.y - at.y).abs() < 0.001);
    }

    #[test]
    fn measured_targets_are_parted_in_pixels_within_the_leaf() {
        let at = Vec2::new(80., 60.);
        let mut discs = [12., 32., 8.].map(|radius| Disc { centre: at, radius });
        let mut again = discs;
        for targets in [&mut discs, &mut again] {
            part_discs(targets, Size2::new(160., 120.), 0.1, 96);
        }
        assert_eq!(discs, again);
        for (i, d) in discs.iter().enumerate() {
            assert!((16.0..=144.0).contains(&d.centre.x));
            assert!((12.0..=108.0).contains(&d.centre.y));
            for other in &discs[..i] {
                let (x, y) = (d.centre.x - other.centre.x, d.centre.y - other.centre.y);
                assert!(x.hypot(y) >= d.radius + other.radius);
            }
        }
    }

    #[test]
    fn a_flat_axis_centres_and_an_empty_input_has_no_extent() {
        assert!(UnitFrame::enclosing([], Size2::default(), 0.1).is_none());
        let frame = UnitFrame::new(Rect::default(), 0.0);
        assert_eq!(frame.project(Vec2::ZERO), Vec2::new(0.5, 0.5));
    }
}
