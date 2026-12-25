use sceno::{LinkKey, Size2, Transform2};
use scenotime::{Revision, SceneEpoch};

use super::*;
use crate::camera::Camera;
use crate::test_scenes::{SceneBuilder, tables};
use crate::view::{SceneView, ViewInput, ViewSettings};
use crate::{LiftSource, PositionSource, ViewId};

const SIZE: Size2 = Size2 { w: 400.0, h: 300.0 };

fn view_of(scene: SceneBuilder, settings: ViewSettings) -> SceneView {
    moved_view(scene, settings, None, None)
}

fn moved_view(
    scene: SceneBuilder,
    settings: ViewSettings,
    motion: Option<&dyn PositionSource>,
    lift: Option<&dyn LiftSource>,
) -> SceneView {
    let tables = tables(scene.build());
    let mut view = SceneView::new(ViewId(1), SIZE, settings);
    view.set_camera(Camera::flat(Vec2::new(100.0, 100.0), 1.0));
    view.present(&ViewInput {
        motion,
        lift,
        ..ViewInput::new(SceneEpoch(1), Revision(1), &tables)
    });
    view
}

fn ends(link: &LinkGeometry) -> (Vec2, Vec2) {
    let points = link.path.points();
    (points[0], points[points.len() - 1])
}

fn near(a: Vec2, b: Vec2) {
    assert!(
        (a.x - b.x).abs() < 0.01 && (a.y - b.y).abs() < 0.01,
        "{a:?} {b:?}"
    );
}

fn pair() -> (SceneBuilder, InstanceId, InstanceId) {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 0.0, 0.0);
    let b = scene.card("b", 100.0, 0.0);
    (scene, a, b)
}

#[test]
fn a_link_stops_at_both_edges_or_runs_to_the_middles() {
    let (mut scene, a, b) = pair();
    scene.link(a, b);
    let view = view_of(scene, ViewSettings::default());
    let (from, to) = ends(&view.links()[0]);
    near(from, Vec2::new(110.0, 100.0));
    near(to, Vec2::new(190.0, 100.0));

    let (mut scene, a, b) = pair();
    scene.link(a, b);
    let settings = ViewSettings {
        links: LinkSettings {
            attach: Attach::PolygonEdge,
            ..LinkSettings::default()
        },
        ..ViewSettings::default()
    };
    let (from, to) = ends(&view_of(scene, settings).links()[0]);
    near(from, Vec2::new(100.0, 100.0));
    near(to, Vec2::new(200.0, 100.0));
}

#[test]
fn parallel_links_keep_apart_whichever_way_they_point() {
    let (mut scene, a, b) = pair();
    scene.link(a, b);
    scene.link(b, a);
    scene.link(a, b);
    let view = view_of(scene, ViewSettings::default());
    let mut heights: Vec<f32> = view.links().iter().map(|link| ends(link).0.y).collect();
    heights.sort_unstable_by(f32::total_cmp);
    assert_eq!(heights, [94.0, 100.0, 106.0]);
    for link in view.links() {
        let middle = link.along(0.5).unwrap().0;
        assert_eq!(view.link_at(middle), Some(link.relation));
    }
}

#[test]
fn a_loop_leaves_and_returns_to_its_own_body() {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 0.0, 0.0);
    for stratum in [LinkStratum::Surface, LinkStratum::Resource] {
        let link = scene.link(a, a);
        scene.scene.relations[link].link_key = Some(LinkKey::new(stratum, "a", "a"));
    }
    let view = view_of(scene, ViewSettings::default());
    let sides: Vec<f32> = view
        .links()
        .iter()
        .map(|link| {
            assert!(link.is_loop());
            let (from, to) = ends(link);
            assert!(
                (from.y - 90.0).abs() < 0.01 || (from.x - 90.0).abs() < 0.01,
                "{from:?}"
            );
            assert!((to.y - 90.0).abs() < 0.01, "{to:?}");
            link.along(0.5).unwrap().0.x - 100.0
        })
        .collect();
    assert!(sides[0] < 0.0 && sides[1] > 0.0, "{sides:?}");
}

#[test]
fn a_raised_item_is_linked_at_its_foot() {
    let (mut scene, a, b) = pair();
    scene.link(a, b);
    let lift = std::collections::HashMap::from([(a, 40.0)]);
    let view = moved_view(scene, ViewSettings::default(), None, Some(&lift));
    let (from, to) = ends(&view.links()[0]);
    near(from, Vec2::new(100.0, 100.0));
    near(to, Vec2::new(190.0, 100.0));
}

#[test]
fn a_route_keeps_its_bend_and_follows_its_ends() {
    let (mut scene, a, b) = pair();
    let link = scene.link(a, b);
    scene.scene.relations[link].points =
        vec![Vec2::ZERO, Vec2::new(50.0, 50.0), Vec2::new(100.0, 0.0)];
    let settings = ViewSettings {
        links: LinkSettings {
            attach: Attach::Middle,
            ..LinkSettings::default()
        },
        ..ViewSettings::default()
    };
    let motion = std::collections::HashMap::from([(b, Vec2::new(100.0, 40.0))]);
    let view = moved_view(scene, settings, Some(&motion), None);
    let points = view.links()[0].path.points();
    near(points[0], Vec2::new(100.0, 100.0));
    near(points[1], Vec2::new(150.0, 170.0));
    near(points[2], Vec2::new(200.0, 140.0));
}

#[test]
fn overlapping_bodies_leave_no_backward_link() {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 0.0, 0.0);
    let b = scene.card("b", 6.0, 0.0);
    scene.link(a, b);
    let view = view_of(scene, ViewSettings::default());
    let (from, to) = ends(&view.links()[0]);
    assert_eq!(from, to);
}

#[test]
fn distance_and_rectangles_follow_the_whole_path() {
    let link = LinkGeometry {
        relation: RelationId(0),
        from: LinkEnd::Item(InstanceId(0)),
        to: LinkEnd::Item(InstanceId(1)),
        path: LinkPath::Bent(vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(100.0, 0.0),
            Vec2::new(100.0, 100.0),
        ]),
    };
    assert_eq!(link.distance_to(Vec2::new(50.0, 5.0)), 5.0);
    assert_eq!(link.distance_to(Vec2::new(107.0, 50.0)), 7.0);
    let rect = |x, y, w, h| Rect::new(Vec2::new(x, y), Size2::new(w, h));
    assert!(link.meets(rect(40.0, -5.0, 10.0, 10.0)), "crosses it");
    assert!(link.meets(rect(-5.0, -5.0, 10.0, 10.0)), "starts in it");
    assert!(!link.meets(rect(20.0, 20.0, 60.0, 60.0)), "goes round it");
    let (at, toward) = link.along(0.75).unwrap();
    assert_eq!((at, toward), (Vec2::new(100.0, 50.0), Vec2::new(0.0, 1.0)));
    assert_eq!(along(&[Vec2::ZERO, Vec2::ZERO], 0.5), None);
}

#[test]
fn a_nested_route_goes_through_its_space() {
    let mut scene = SceneBuilder::new();
    let space = scene.scene.push_space(
        sceno::Scene::WORLD,
        Transform2::translation(50.0, 20.0),
        None,
    );
    let a = scene.card("a", 0.0, 0.0);
    let b = scene.card("b", 100.0, 0.0);
    for item in [a, b] {
        scene.at(item).space = space;
    }
    let link = scene.link(a, b);
    let relation = &mut scene.scene.relations[link];
    relation.space = space;
    relation.points = vec![Vec2::ZERO, Vec2::new(50.0, 30.0), Vec2::new(100.0, 0.0)];
    let view = view_of(scene, ViewSettings::default());
    near(view.links()[0].path.points()[1], Vec2::new(200.0, 150.0));
}

#[test]
fn a_link_to_a_folded_group_stops_at_its_disc() {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 0.0, 0.0);
    let hidden = [scene.card("b", 90.0, 0.0), scene.card("c", 110.0, 0.0)];
    scene.link(a, hidden[0]);
    scene.scene.folds.push(sceno::Fold {
        members: hidden.to_vec(),
        stand_in: sceno::StandIn::Summary { label: None },
        rule: None,
        boundary: None,
        label: None,
    });
    let view = view_of(scene, ViewSettings::default());
    let radius = view.folds()[0].radius;
    let points = view.links()[0].path.points();
    assert_eq!(points[0], Vec2::new(110.0, 100.0));
    assert!((points[1].x - (200.0 - radius)).abs() < 0.01, "{points:?}");
}
