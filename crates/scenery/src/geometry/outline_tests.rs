use super::*;
use crate::test_scenes::Seeded;

fn outlines() -> Vec<Outline> {
    let size = Size2::new(40.0, 24.0);
    vec![
        Outline::boxed(size, 0.0),
        Outline::boxed(size, 7.0),
        Outline::Ellipse { size },
        Outline::of_silhouette(Silhouette::Diamond, size, 0.0),
        Outline::of_silhouette(Silhouette::Hexagon, size, 0.0),
        Outline::of_footprint(&Footprint::Polygon {
            points: vec![
                Vec2::new(-20.0, -12.0),
                Vec2::new(20.0, -12.0),
                Vec2::new(0.0, 0.0),
                Vec2::new(20.0, 12.0),
                Vec2::new(-20.0, 12.0),
            ],
        }),
        Outline::of_footprint(&Footprint::Path {
            points: vec![
                Vec2::new(-15.0, 0.0),
                Vec2::new(0.0, 8.0),
                Vec2::new(15.0, 0.0),
            ],
            width: 6.0,
        }),
    ]
}

#[test]
fn a_line_enters_and_leaves_where_containment_changes() {
    let mut seed = Seeded::new(5);
    for outline in outlines() {
        for _ in 0..400 {
            let (a, b) = (seed.point(40.0), seed.point(40.0));
            let at = |t: f32| Vec2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
            let inside: Vec<f32> = (0..=2000)
                .map(|step| step as f32 / 2000.0)
                .filter(|&t| outline.contains(at(t)))
                .collect();
            let found = outline.line_inside(a, b);
            match (inside.first(), inside.last(), found) {
                (Some(first), Some(last), Some((enter, leave))) => assert!(
                    (enter - first).abs() < 0.002 && (leave - last).abs() < 0.002,
                    "{outline:?} {a:?} {b:?}: {first}..{last} against {enter}..{leave}"
                ),
                (None, None, Some((enter, leave))) => assert!(
                    leave - enter < 0.002,
                    "{outline:?}: the samples missed {enter}..{leave}"
                ),
                (None, None, None) => {},
                other => panic!("{outline:?} {a:?} {b:?}: {other:?}"),
            }
        }
    }
}

#[test]
fn mapped_bounds_hold_the_whole_outline_and_little_more() {
    let map = Affine2 {
        x: Vec2::new(1.2, 0.7),
        y: Vec2::new(-0.6, 0.9),
        translate: Vec2::new(30.0, -8.0),
    };
    for outline in outlines() {
        let bounds = outline.mapped_bounds(&map).unwrap();
        let (mut low, mut high) = (Vec2::new(1e9, 1e9), Vec2::new(-1e9, -1e9));
        for step in 0..=400 {
            for other in 0..=400 {
                let p = Vec2::new(step as f32 / 8.0 - 25.0, other as f32 / 8.0 - 25.0);
                if outline.contains(p) {
                    let at = map.apply(p);
                    low = Vec2::new(low.x.min(at.x), low.y.min(at.y));
                    high = Vec2::new(high.x.max(at.x), high.y.max(at.y));
                }
            }
        }
        let far = Vec2::new(
            bounds.origin.x + bounds.size.w,
            bounds.origin.y + bounds.size.h,
        );
        assert!(bounds.origin.x <= low.x + 1e-3 && bounds.origin.y <= low.y + 1e-3);
        assert!(far.x >= high.x - 1e-3 && far.y >= high.y - 1e-3);
        if !matches!(&outline, Outline::Shape(shape) if matches!(**shape, Footprint::Path { .. })) {
            assert!(
                low.x - bounds.origin.x < 0.4 && far.x - high.x < 0.4,
                "{outline:?}"
            );
        }
    }
}

#[test]
fn the_edge_toward_a_direction_is_on_the_outline() {
    for outline in outlines() {
        for step in 0..32 {
            let angle = step as f32 / 32.0 * std::f32::consts::TAU;
            let toward = Vec2::new(angle.cos(), angle.sin());
            let Some(edge) = outline.edge_toward(toward) else {
                assert!(!outline.contains(Vec2::ZERO), "{outline:?}");
                continue;
            };
            let beyond = Vec2::new(
                edge.x * 1.001 + toward.x * 0.01,
                edge.y * 1.001 + toward.y * 0.01,
            );
            assert!(!outline.contains(beyond), "{outline:?} {step}");
        }
        assert_eq!(outline.edge_toward(Vec2::ZERO), None);
    }
}

#[test]
fn a_mark_shapes_the_footprint() {
    let rect = Footprint::Rect {
        size: Size2::new(30.0, 10.0),
    };
    let worn = |body, radius| Outline::of_body(body, &rect, radius);
    let corner = Vec2::new(14.9, 4.9);
    assert!(worn(Body::None, 0.0).contains(corner));
    assert!(!worn(Body::None, 4.0).contains(corner));
    assert!(worn(Body::Silhouette(Silhouette::Square), 4.0).contains(corner));
    for shape in [
        Silhouette::RoundedSquare,
        Silhouette::Circle,
        Silhouette::Diamond,
        Silhouette::Hexagon,
    ] {
        let outline = worn(Body::Silhouette(shape), 4.0);
        assert!(!outline.contains(corner), "{shape:?}");
        assert_eq!(outline.bounds().unwrap().size, Size2::new(30.0, 10.0));
    }
    assert!(Outline::of_footprint(&Footprint::Point).is_nothing());
}
