use super::*;

#[test]
fn keys_walk_select_and_open() {
    let mut stage = plain();
    let key = |key| Input::Key {
        key,
        held: Modifiers::NONE,
    };
    let (a, b) = (stage.item(stage.a), stage.item(stage.b));
    assert_eq!(stage.ask([key(Key::Next)]), [ViewRequest::Focus(a)]);
    let right = Key::Arrow(Direction::Right);
    assert_eq!(stage.ask([key(right)]), [ViewRequest::Focus(b)]);
    assert!(!stage.send(key(right)).used, "nothing lies further right");
    assert_eq!(
        stage.ask([key(Key::Next)]),
        [ViewRequest::Focus(a)],
        "it goes round"
    );
    let toggled = stage.select(stage.a, SelectMode::Toggle);
    assert_eq!(stage.ask([key(Key::Select)]), [toggled]);
    assert_eq!(stage.ask([key(Key::Activate)]), [ViewRequest::Activate(a)]);
    stage.tables.items[stage.a.0 as usize] = None;
    stage.present();
    assert!(
        !stage.send(key(Key::Activate)).used,
        "the focused item is gone"
    );
}

#[test]
fn stepping_visits_what_a_screen_reader_reads_in_its_order() {
    let mut seed = crate::test_scenes::Seeded::new(5);
    for _ in 0..50 {
        let mut stage = plain();
        stage.tables = tables(crate::test_scenes::crowded(&mut seed));
        stage.present();
        let read: Vec<Target> = stage.view.semantics().iter().map(|s| s.target).collect();
        let step = |key| Input::Key {
            key,
            held: Modifiers::NONE,
        };
        let mut walked = Vec::new();
        for _ in 0..read.len() {
            assert!(stage.send(step(Key::Next)).used);
            walked.extend(stage.gestures.focus());
        }
        assert_eq!(walked, read);
        let items = stage.view.items().count();
        let shown = read.iter().filter(|target| target.item().is_some());
        assert_eq!(shown.count(), items, "every item is a stop");
        stage.send(step(Key::Next));
        assert_eq!(stage.gestures.focus(), read.first().copied());
        stage.send(step(Key::Previous));
        assert_eq!(stage.gestures.focus(), read.last().copied());
    }
}
