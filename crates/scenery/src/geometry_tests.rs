use super::*;
use crate::camera::Camera;
use crate::order::StackKey;

fn item(stance: Stance, sizing: Sizing, lift: f32) -> ItemGeometry {
    ItemGeometry {
        instance: InstanceId(0),
        ground: Vec2::ZERO,
        lift,
        to_screen: Affine2::IDENTITY,
        stance,
        sizing,
        body: Outline::boxed(Size2::new(20.0, 10.0), 0.0),
        hit: None,
        bounds: Rect::default(),
        key: StackKey {
            layer: 0,
            depth: 0,
            order: 0,
            instance: 0,
        },
    }
}

fn tilted() -> Projector {
    Camera {
        offset: Vec2::new(100.0, 50.0),
        zoom: 2.0,
        yaw: 0.0,
        tilt: 0.5,
    }
    .projector()
    .unwrap()
}

#[test]
fn an_upright_item_keeps_its_shape_and_a_ground_item_is_foreshortened() {
    let placed = Affine2::placed(1.0, Vec2::new(10.0, 20.0));
    let mut upright = item(Stance::Upright, Sizing::World, 0.0);
    assert!(upright.project(&tilted(), &placed));
    assert_eq!(upright.centre(), Vec2::new(120.0, 70.0));
    assert_eq!(upright.bounds.size, Size2::new(40.0, 20.0));
    let mut flat = item(Stance::Ground, Sizing::World, 0.0);
    assert!(flat.project(&tilted(), &placed));
    assert_eq!(flat.bounds.size, Size2::new(40.0, 10.0));
}

#[test]
fn lift_raises_the_picture_and_leaves_the_foot() {
    let mut raised = item(Stance::Upright, Sizing::World, 15.0);
    raised.project(&tilted(), &Affine2::placed(1.0, Vec2::new(10.0, 20.0)));
    assert_eq!(raised.centre(), Vec2::new(120.0, 40.0));
    assert_eq!(raised.foot(&tilted()), Vec2::new(120.0, 70.0));
    assert_eq!(raised.ground, Vec2::new(10.0, 20.0));
    assert!(raised.hits(Vec2::new(120.0, 40.0), 0.0));
    assert!(
        !raised.hits(Vec2::new(120.0, 70.0), 0.0),
        "the foot is bare ground"
    );
}

#[test]
fn a_screen_sized_item_ignores_the_zoom() {
    let mut fixed = item(Stance::Upright, Sizing::Screen, 0.0);
    for zoom in [0.05, 1.0, 6.0] {
        let camera = Camera::flat(Vec2::ZERO, zoom).projector().unwrap();
        fixed.project(&camera, &Affine2::placed(1.0, Vec2::new(10.0, 0.0)));
        assert_eq!(fixed.bounds.size, Size2::new(20.0, 10.0));
        assert_eq!(fixed.centre(), Vec2::new(10.0 * zoom, 0.0));
        assert!(fixed.hits(Vec2::new(10.0 * zoom + 9.0, 0.0), 0.0));
    }
}

#[test]
fn a_hit_shape_changes_the_click_and_not_the_bounds() {
    let mut target = item(Stance::Ground, Sizing::World, 0.0);
    target.hit = Some(Outline::boxed(Size2::new(60.0, 60.0), 0.0));
    let camera = Camera::default().projector().unwrap();
    target.project(&camera, &Affine2::IDENTITY);
    assert_eq!(target.bounds.size, Size2::new(20.0, 10.0));
    assert!(target.hits(Vec2::new(25.0, 25.0), 0.0));
    target.hit = Some(Outline::boxed(Size2::new(4.0, 4.0), 0.0));
    assert!(!target.hits(Vec2::new(8.0, 0.0), 0.0));
}

#[test]
fn a_tiny_item_answers_within_the_least_reach() {
    let mut dot = item(Stance::Upright, Sizing::World, 0.0);
    dot.body = Outline::Nothing;
    let camera = Camera::default().projector().unwrap();
    assert!(dot.project(&camera, &Affine2::placed(1.0, Vec2::new(5.0, 5.0))));
    assert!(dot.hits(Vec2::new(9.0, 5.0), 4.0));
    assert!(!dot.hits(Vec2::new(9.5, 5.0), 4.0));
    assert!(
        !dot.hits(Vec2::new(5.0, 5.0), 0.0),
        "it covers nothing by itself"
    );
}

#[test]
fn a_transform_that_cannot_be_undone_is_not_shown() {
    let camera = Camera::default().projector().unwrap();
    let mut target = item(Stance::Ground, Sizing::World, 0.0);
    for placed in [
        Affine2::placed(0.0, Vec2::ZERO),
        Affine2::placed(f32::NAN, Vec2::ZERO),
        Affine2::placed(1.0, Vec2::new(f32::INFINITY, 0.0)),
    ] {
        assert!(!target.project(&camera, &placed), "{placed:?}");
    }
}

#[test]
fn an_affine_undoes_itself_and_composes_like_a_scene_transform() {
    let outer = Transform2 {
        translate: Vec2::new(7.0, -3.0),
        scale: 1.5,
        rotate: 0.8,
    };
    let inner = Transform2 {
        translate: Vec2::new(-2.0, 4.0),
        scale: 0.6,
        rotate: -1.9,
    };
    let near = |a: Vec2, b: Vec2| {
        assert!(
            (a.x - b.x).abs() < 1e-4 && (a.y - b.y).abs() < 1e-4,
            "{a:?} {b:?}"
        );
    };
    let at = Vec2::new(11.0, 5.0);
    let both = Affine2::from_transform(&outer).then(&Affine2::from_transform(&inner));
    near(both.apply(at), outer.apply(inner.apply(at)));
    near(placed_in_world(&outer, &inner).apply(at), both.apply(at));
    near(both.inverse().unwrap().apply(both.apply(at)), at);
    assert_eq!(Affine2::placed(0.0, Vec2::ZERO).inverse(), None);
}
