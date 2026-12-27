use sceno::{Fold, StandIn};

use super::*;

fn folded(stand_in: StandIn) -> SceneTables {
    let mut scene = star(&[(0.0, 0.0), (200.0, 0.0), (240.0, 0.0), (240.0, 60.0)]);
    scene.folds.push(Fold {
        members: vec![InstanceId(1), InstanceId(2), InstanceId(3)],
        stand_in,
        label: None,
        rule: None,
        boundary: None,
    });
    tables(scene)
}

#[test]
fn a_summary_is_one_body_and_its_members_ride_along() {
    let tables = folded(StandIn::Summary { label: None });
    let mut shifter = Shifter::default();
    shifter.bind(SceneEpoch(1), &tables, &SceneBodies);
    let summary = BodyId::Fold(scenotime::FoldId(0));
    assert_eq!(shifter.bodies().len(), 2);
    assert_eq!(shifter.bodies().links().len(), 1, "three links, one pair");
    assert!(shifter.grab(summary));
    let middle = shifter.body_position(summary).unwrap();
    shifter.carry_by(Vec2::new(10.0, 20.0));
    assert!(near(at(&shifter, 1), Vec2::new(210.0, 20.0), 0.01));
    assert!(near(at(&shifter, 3), Vec2::new(250.0, 80.0), 0.01));

    let mut view = SceneView::new(ViewId(1), Size2::new(800.0, 600.0), ViewSettings::default());
    view.present(&ViewInput {
        motion: Some(&shifter),
        ..ViewInput::new(SceneEpoch(1), Revision(1), &tables)
    });
    let shown = view.folds()[0].ground;
    let carried = Vec2::new(middle.x + 10.0, middle.y + 20.0);
    assert!(near(shown, carried, 0.01), "{shown:?} and {carried:?}");
}

#[test]
fn a_member_that_stands_in_takes_the_links_of_the_rest() {
    let tables = folded(StandIn::Member(InstanceId(2)));
    let mut shifter = Shifter::default();
    shifter.bind(SceneEpoch(1), &tables, &SceneBodies);
    assert_eq!(shifter.bodies().len(), 2);
    let key = |index| shifter.bodies().key(item(index)).unwrap();
    assert_eq!(shifter.bodies().links(), [(key(0), key(2))]);
    assert_eq!(shifter.position(InstanceId(1)), None, "hidden");
}

#[test]
fn a_nested_space_decides_where_home_is() {
    let mut scene = star(&[(0.0, 0.0), (10.0, 5.0)]);
    let nested = scene.push_space(
        Scene::WORLD,
        Transform2 {
            translate: Vec2::new(100.0, 200.0),
            scale: 2.0,
            rotate: 0.0,
        },
        None,
    );
    scene.items[1].space = nested;
    let mut shifter = Shifter::default();
    shifter.bind(SceneEpoch(1), &tables(scene), &SceneBodies);
    assert!(near(at(&shifter, 1), Vec2::new(120.0, 210.0), 0.01));
}

#[test]
fn a_host_with_a_running_controller_gets_the_same_riders_and_supplies_its_keys() {
    let tables = folded(StandIn::Summary { label: None });
    let keys = Keys::Supplied(Box::new(|body| match body {
        BodyId::Item(id) => NodeKey::new(id.0 as usize + 10),
        BodyId::Fold(_) => NodeKey::new(31),
    }));
    let bodies = Bodies::from_tables(&tables, keys, &SceneBodies);
    assert_eq!(bodies.len(), 2);
    assert_eq!(bodies.links(), [(NodeKey::new(10), NodeKey::new(31))]);
    let mut shifter = Shifter::default();
    shifter.bind(SceneEpoch(1), &tables, &SceneBodies);
    for i in 0..4 {
        let id = InstanceId(i);
        assert_eq!(bodies.carrier(id), shifter.bodies().carrier(id));
    }
}
