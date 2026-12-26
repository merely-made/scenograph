use super::*;

/// Turning motion on and off leaves the scene, its ids and what a view shows without it as
/// they were.
#[test]
fn motion_is_an_overlay() {
    let tables = tables(star(&grid()));
    let before = tables.clone();
    let mut view = SceneView::new(ViewId(1), Size2::new(800.0, 600.0), ViewSettings::default());
    let still = ViewInput::new(SceneEpoch(1), Revision(1), &tables);
    let solved = |view: &mut SceneView| {
        view.present(&still);
        view.items()
            .map(|item| (item.instance, item.ground, item.bounds))
            .collect::<Vec<_>>()
    };
    let at_rest = solved(&mut view);

    let mut shifter = Shifter::default();
    shifter.set_forces(law(PhysicsLaw::Charge));
    for round in 0..3 {
        shifter.bind(SceneEpoch(1), &tables, &SceneBodies);
        run(&mut shifter, 60);
        view.present(&ViewInput {
            motion: Some(&shifter),
            ..still
        });
        let moving: Vec<_> = view.items().map(|item| item.instance).collect();
        let ids: Vec<_> = at_rest.iter().map(|(id, _, _)| *id).collect();
        assert_eq!(moving, ids, "round {round}");
        assert!(
            view.items()
                .zip(&at_rest)
                .any(|(item, (_, was, _))| !near(item.ground, *was, 5.0)),
            "round {round}: the law moved something"
        );
        assert_eq!(solved(&mut view), at_rest, "round {round}: motion off");
        assert_eq!(
            tables, before,
            "round {round}: the scene was not written to"
        );
    }
}

#[test]
fn a_sample_from_before_a_rebind_or_a_removal_is_discarded() {
    let mut tables = tables(star(&grid()));
    let mut shifter = Shifter::default();
    shifter.bind(SceneEpoch(1), &tables, &SceneBodies);
    let current = shifter.sample();
    assert_eq!(current.positions.len(), 14);
    assert!(shifter.accept(current.clone()).is_some());

    tables.items[3] = None;
    tables.item_order[3] = None;
    tables.relations[2] = None;
    let removal = ChangeSet {
        items: vec![InstanceId(3)],
        links: true,
        ..ChangeSet::default()
    };
    shifter.patch(&tables, &removal, &SceneBodies);
    assert_eq!(shifter.accept(current), None, "a removed item is in it");
    assert_eq!(shifter.position(InstanceId(3)), None);

    let current = shifter.sample();
    shifter.bind(SceneEpoch(1), &tables, &SceneBodies);
    assert_eq!(shifter.accept(current), None, "the same epoch, bound again");
    let current = shifter.sample();
    shifter.bind(SceneEpoch(2), &tables, &SceneBodies);
    assert_eq!(shifter.accept(current), None, "another epoch");
}

/// Pinned, anchored and seeded bodies under pin, release, pause and restore.
#[test]
fn each_role_says_where_a_body_ends() {
    let tables = tables(star(&[(0.0, 0.0), (30.0, 0.0), (0.0, 30.0)]));
    let homes = [Vec2::ZERO, Vec2::new(30.0, 0.0), Vec2::new(0.0, 30.0)];
    let roles = Roles {
        items: BTreeMap::from([
            (InstanceId(0), Role::Pinned),
            (InstanceId(1), Role::Anchored),
        ]),
        ..Roles::default()
    };
    let mut shifter = Shifter::default();
    shifter.set_forces(law(PhysicsLaw::Charge));
    shifter.set_roles(roles.clone());
    shifter.bind(SceneEpoch(1), &tables, &SceneBodies);
    run(&mut shifter, 40);
    assert_eq!(at(&shifter, 0), homes[0], "a pin does not move");
    assert!(!near(at(&shifter, 1), homes[1], 1.0), "an anchor gives way");
    assert!(!near(at(&shifter, 2), homes[2], 1.0));

    shifter.pause();
    let paused = at(&shifter, 2);
    assert_eq!(at(&shifter, 0), homes[0]);
    assert_eq!(at(&shifter, 1), homes[1], "paused: an anchor is home");
    assert!(!near(paused, homes[2], 1.0), "paused: a seeded item stays");
    assert!(!shifter.advance() && !shifter.is_settling());
    assert_eq!(at(&shifter, 2), paused);

    shifter.resume();
    assert!(shifter.advance());
    run(&mut shifter, 800);
    assert_eq!(at(&shifter, 1), homes[1], "at rest an anchor comes home");

    shifter.set_roles(Roles::default());
    run(&mut shifter, 40);
    assert!(!near(at(&shifter, 0), homes[0], 0.5), "released, it moves");

    shifter.pause();
    shifter.restore();
    for (index, home) in homes.iter().enumerate() {
        assert_eq!(at(&shifter, index as u32), *home, "restored");
    }
}

#[test]
fn a_dropped_body_goes_where_its_role_says_and_nothing_is_saved() {
    let tables = tables(star(&[(0.0, 0.0), (300.0, 0.0), (0.0, 300.0)]));
    let before = tables.clone();
    let roles = Roles {
        items: BTreeMap::from([
            (InstanceId(0), Role::Pinned),
            (InstanceId(1), Role::Anchored),
        ]),
        ..Roles::default()
    };
    let to = Vec2::new(120.0, 90.0);
    for paused in [false, true] {
        let mut shifter = Shifter::default();
        shifter.set_roles(roles.clone());
        shifter.bind(SceneEpoch(1), &tables, &SceneBodies);
        if paused {
            shifter.pause();
        }
        for instance in 0..3 {
            let home = tables.items[instance as usize]
                .as_ref()
                .unwrap()
                .transform
                .translate;
            assert!(shifter.grab(item(instance)));
            assert!(!shifter.grab(item((instance + 1) % 3)), "one at a time");
            assert!(!shifter.carry(Vec2::new(f32::NAN, 0.0)));
            assert!(shifter.carry(to));
            assert_eq!(at(&shifter, instance), to, "under the pointer at once");
            shifter.advance();
            assert_eq!(at(&shifter, instance), to);
            let moved = shifter.drop_grabbed().unwrap();
            assert_eq!((moved.body, moved.at), (item(instance), to));
            assert!(!shifter.carry(to) && shifter.drop_grabbed().is_none());
            let landed = at(&shifter, instance);
            match instance {
                0 => assert_eq!(landed, home, "a pinned item is home at once"),
                1 if paused => assert_eq!(landed, home),
                _ => assert_eq!(landed, to),
            }
            assert!(shifter.grab(item(instance)));
            let from = at(&shifter, instance);
            shifter.carry_by(Vec2::new(40.0, 0.0));
            shifter.cancel_grab();
            assert_eq!(at(&shifter, instance), from, "cancelled");
        }
        if !paused {
            run(&mut shifter, 800);
            assert_eq!(at(&shifter, 1), Vec2::new(300.0, 0.0), "the anchor is home");
        }
        assert_eq!(tables, before);
    }
}

#[test]
fn an_encoded_axis_holds_its_value_except_in_the_hand() {
    let mut tables = tables(star(&grid()));
    let mut shifter = Shifter::default();
    shifter.set_forces(law(PhysicsLaw::Charge));
    shifter.set_encoded_axes(Axes { x: true, y: false });
    shifter.bind(SceneEpoch(1), &tables, &SceneBodies);
    run(&mut shifter, 120);
    let held = |shifter: &Shifter, tables: &SceneTables| {
        (0..14).all(|index| {
            let home = tables.items[index].as_ref().unwrap().transform.translate;
            (at(shifter, index as u32).x - home.x).abs() < 0.01
        })
    };
    assert!(held(&shifter, &tables));
    assert!((0..14).any(|index| (at(&shifter, index).y - grid()[index as usize].1).abs() > 5.0));

    shifter.grab(item(4));
    shifter.carry(Vec2::new(900.0, 500.0));
    shifter.advance();
    assert_eq!(at(&shifter, 4), Vec2::new(900.0, 500.0));
    shifter.drop_grabbed();
    assert_eq!(at(&shifter, 4), Vec2::new(160.0, 500.0));

    let free = at(&shifter, 6).y;
    tables.items[6].as_mut().unwrap().transform.translate.x = 77.0;
    let change = ChangeSet {
        items: vec![InstanceId(6)],
        ..ChangeSet::default()
    };
    shifter.patch(&tables, &change, &SceneBodies);
    assert!(near(at(&shifter, 6), Vec2::new(77.0, free), 0.01));
    assert!(held(&shifter, &tables));
}

#[test]
fn a_patch_keeps_places_and_a_removed_item_leaves_the_hand() {
    let mut tables = tables(star(&grid()[..4]));
    let mut shifter = Shifter::default();
    shifter.set_forces(law(PhysicsLaw::Charge));
    shifter.bind(SceneEpoch(1), &tables, &SceneBodies);
    run(&mut shifter, 60);
    let was = at(&shifter, 1);
    let binding = shifter.binding();
    let mut added = tables.items[0].clone().unwrap();
    added.transform.translate = Vec2::new(500.0, 500.0);
    tables.items.push(Some(added));
    tables.item_order.push(Some(4));
    let addition = ChangeSet {
        items: vec![InstanceId(4)],
        ..ChangeSet::default()
    };
    struct Beside;
    impl BodySource for Beside {
        fn start(&self, body: BodyId) -> Option<Vec2> {
            (body == item(4)).then_some(Vec2::new(480.0, 490.0))
        }
    }
    shifter.patch(&tables, &addition, &Beside);
    assert_eq!(at(&shifter, 1), was, "a body already there stays");
    assert_eq!(
        at(&shifter, 4),
        Vec2::new(480.0, 490.0),
        "at the host's start"
    );
    assert_eq!(shifter.binding(), binding, "nothing went away");

    assert!(shifter.grab(item(4)));
    tables.items[4] = None;
    tables.item_order[4] = None;
    shifter.patch(&tables, &addition, &SceneBodies);
    assert_eq!(shifter.grabbed(), None);
    assert!(!shifter.carry(Vec2::ZERO));
}

/// Seiche orders bodies by key, so a layout is repeated only under the keys it had.
#[test]
fn supplied_keys_repeat_a_layout_whatever_order_the_scene_lists_items_in() {
    let places = grid();
    let layout = |order: &[usize], supplied: bool| {
        let mut scene = star(&places);
        let items = order.iter().map(|&was| scene.items[was].clone()).collect();
        let now = |was: InstanceId| {
            let place = order.iter().position(|&index| index == was.0 as usize);
            InstanceId(place.unwrap() as u32)
        };
        scene.items = items;
        for relation in &mut scene.relations {
            relation.from = now(relation.from);
            relation.to = now(relation.to);
        }
        let order = order.to_vec();
        let recorded = order.clone();
        let keys = if supplied {
            Keys::Supplied(Box::new(move |body| match body {
                BodyId::Item(id) => NodeKey::new(recorded[id.0 as usize]),
                BodyId::Fold(_) => unreachable!("the scene has no folds"),
            }))
        } else {
            Keys::Assigned
        };
        let physics = Physics::inline(seiche::Simulation::new(), 0);
        let mut shifter = Shifter::new(physics, keys, ShifterSettings::default());
        shifter.set_forces(law(PhysicsLaw::Charge));
        shifter.bind(SceneEpoch(1), &tables(scene), &SceneBodies);
        run(&mut shifter, 200);
        let mut out = vec![(0, 0); order.len()];
        for (now, place) in bits(&shifter).into_iter().enumerate() {
            out[order[now]] = place;
        }
        out
    };
    let straight: Vec<usize> = (0..14).collect();
    let mixed = [5, 0, 13, 2, 9, 1, 11, 3, 12, 4, 10, 6, 8, 7];
    let recorded = layout(&straight, false);
    assert_eq!(layout(&mixed, true), recorded);
    assert_ne!(
        layout(&mixed, false),
        recorded,
        "the scene order would otherwise change it"
    );
}

#[test]
fn a_hold_the_scene_was_solved_with_is_the_bodys_role() {
    struct Anchors;
    impl BodySource for Anchors {
        fn hold(&self, body: BodyId) -> Option<Hold> {
            (body != item(2)).then_some(Hold::Anchored)
        }
    }
    let mut scene = star(&grid()[..3]);
    let source = scene.sources[0].clone();
    let placement = sceno::HeldPlacement::pinned(source, scene.items[0].transform.translate);
    scene.honored_holds.push(HonoredHold {
        instance: InstanceId(0),
        placement,
    });
    let mut shifter = Shifter::default();
    shifter.bind(SceneEpoch(1), &tables(scene), &Anchors);
    let role = |shifter: &Shifter, index| shifter.role(item(index)).unwrap();
    assert_eq!(role(&shifter, 0), Role::Pinned, "the scene reports the pin");
    assert_eq!(role(&shifter, 1), Role::Anchored, "the host knows the rest");
    assert_eq!(role(&shifter, 2), Role::Seeded);
    shifter.set_roles(Roles {
        default: Role::Pinned,
        items: BTreeMap::from([(InstanceId(0), Role::Seeded)]),
        ..Roles::default()
    });
    assert_eq!(
        role(&shifter, 0),
        Role::Seeded,
        "the user's own choice wins"
    );
    assert_eq!(role(&shifter, 1), Role::Anchored);
    assert_eq!(role(&shifter, 2), Role::Pinned);
}

#[test]
fn a_law_that_never_rests_keeps_asking_for_frames() {
    let mut shifter = Shifter::default();
    shifter.set_forces(law(PhysicsLaw::Orbit));
    shifter.bind(SceneEpoch(1), &tables(star(&grid())), &SceneBodies);
    for _ in 0..600 {
        assert!(shifter.advance());
    }
    shifter.set_forces(law(PhysicsLaw::Charge));
    run(&mut shifter, 800);
    let revision = shifter.revision();
    assert!(!shifter.advance(), "charge comes to rest");
    assert_eq!(shifter.revision(), revision, "and nothing changes after");
}
