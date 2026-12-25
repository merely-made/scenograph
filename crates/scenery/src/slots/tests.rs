use sceno::{InstanceId, Size2, Vec2};
use scenotime::{Revision, SceneEpoch, SceneSnapshot};

use super::*;
use crate::camera::Camera;
use crate::test_scenes::{SceneBuilder, snapshot};
use crate::view::{PlainMarks, ViewInput, ViewSettings};

const SIZE: Size2 = Size2 { w: 400.0, h: 300.0 };

fn two_cards() -> (SceneSnapshot, InstanceId, InstanceId) {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 100.0, 100.0);
    let b = scene.card("b", 200.0, 100.0);
    (snapshot(scene.build()), a, b)
}

fn show(view: &mut SceneView, snap: &SceneSnapshot) {
    view.present(&ViewInput::new(snap.epoch, snap.revision, &snap.tables));
}

fn mounted(snap: &SceneSnapshot) -> SceneView {
    let mut view = SceneView::new(ViewId(1), SIZE, ViewSettings::default());
    show(&mut view, snap);
    view
}

fn content(text: &str) -> SlotAnswer<String> {
    SlotAnswer::Content {
        content: text.to_owned(),
        measured: None,
    }
}

#[test]
fn a_slot_that_stops_being_allowed_shows_and_hears_nothing() {
    let (snap, a, b) = two_cards();
    let view = mounted(&snap);
    let wishes = [SlotWish::new(a), SlotWish::new(b)];
    for refusal in [Refusal::Denied, Refusal::Withdrawn, Refusal::Failed] {
        let mut slots = Slots::new(0, SlotSettings::default());
        slots.refresh(&view, &wishes, &mut |_: &SlotAsk| content("page"));
        // Allowed first: the content and its input both arrive.
        assert_eq!(slots.content(&view, a), Some(&"page".to_owned()));
        let (shown, local) = slots.slot_at(&view, Vec2::new(95.0, 105.0)).unwrap();
        assert_eq!(local, Vec2::new(5.0, 15.0));
        let held = shown.slot;
        assert_eq!(
            slots.route(&view, held, Vec2::new(95.0, 105.0)),
            Route::Live(local)
        );

        let changes = slots.refresh(&view, &wishes, &mut |ask: &SlotAsk| {
            if ask.slot.item.id == a {
                SlotAnswer::Refused(refusal)
            } else {
                content("page")
            }
        });
        assert_eq!(changes.ended, [held]);
        assert_eq!(slots.content(&view, a), None);
        assert_eq!(slots.slot(&view, a), None);
        assert!(slots.slot_at(&view, Vec2::new(95.0, 105.0)).is_none());
        assert_eq!(
            slots.route(&view, held, Vec2::new(95.0, 105.0)),
            Route::Refused
        );
        assert_eq!(slots.refusal(a), Some(refusal));
        assert!(slots.content(&view, b).is_some(), "the other one stays");

        // Allowed again, it is a new binding, and the old one stays dead.
        slots.refresh(&view, &wishes, &mut |_: &SlotAsk| content("again"));
        assert!(!slots.accepts(held));
        assert!(!slots.take_measure(held, Size2::new(9.0, 9.0)));
        assert_ne!(slots.slot(&view, a).unwrap().slot, held);
    }
}

#[test]
fn content_nested_too_deep_is_refused_without_asking() {
    let (snap, a, _) = two_cards();
    let view = mounted(&snap);
    let settings = SlotSettings { max_depth: 2 };
    for (depth, allowed) in [(0, true), (1, true), (2, false), (3, false)] {
        let mut asked = 0;
        let mut slots = Slots::new(depth, settings);
        slots.refresh(&view, &[SlotWish::new(a)], &mut |ask: &SlotAsk| {
            asked += 1;
            assert_eq!(ask.depth, depth);
            content("page")
        });
        assert_eq!(
            (asked == 1, slots.content(&view, a).is_some()),
            (allowed, allowed)
        );
        let refusal = (!allowed).then_some(Refusal::TooDeep);
        assert_eq!(slots.refusal(a), refusal);
    }
}

#[test]
fn zooming_changes_the_scale_and_never_the_allocation() {
    let (snap, a, _) = two_cards();
    let mut view = mounted(&snap);
    let mut slots = Slots::new(0, SlotSettings::default());
    let mut asks = Vec::new();
    for zoom in [0.5, 1.0, 3.0] {
        view.set_camera(Camera::flat(Vec2::ZERO, zoom));
        show(&mut view, &snap);
        slots.refresh(&view, &[SlotWish::new(a)], &mut |ask: &SlotAsk| {
            asks.push((ask.allocation, ask.scale));
            content("page")
        });
    }
    let size = Size2::new(20.0, 20.0);
    assert_eq!(asks, [(size, 0.5), (size, 1.0), (size, 3.0)]);
}

#[test]
fn measured_content_resizes_its_item_and_assigned_content_does_not() {
    let (snap, a, b) = two_cards();
    let mut view = mounted(&snap);
    let mut slots = Slots::new(0, SlotSettings::default());
    let offer = Size2::new(60.0, 1000.0);
    let wishes = [
        SlotWish {
            sizing: SlotSizing::Measured,
            inset: 2.0,
            offer: Some(offer),
            ..SlotWish::new(a)
        },
        SlotWish::new(b),
    ];
    // Text of 1,800 square units, as wide as the room it is given.
    let mut host = |ask: &SlotAsk| SlotAnswer::Content {
        content: String::new(),
        measured: Some(Size2::new(ask.allocation.w, 1800.0 / ask.allocation.w)),
    };
    let changes = slots.refresh(&view, &wishes, &mut host);
    assert_eq!(changes.resized, [a]);
    let settings = *view.settings();
    for _ in 0..3 {
        let marks = MeasuredMarks {
            marks: &PlainMarks,
            slots: &slots,
            settings,
            view: view.id(),
            epoch: snap.epoch,
        };
        view.present(&ViewInput {
            marks: &marks,
            ..ViewInput::new(snap.epoch, snap.revision, &snap.tables)
        });
        assert_eq!(view.item(a).unwrap().bounds.size, Size2::new(64.0, 34.0));
        assert_eq!(view.item(b).unwrap().bounds.size, Size2::new(20.0, 20.0));
        let changes = slots.refresh(&view, &wishes, &mut host);
        assert!(changes.resized.is_empty(), "it settles at once");
    }
    assert_eq!(
        slots.slot(&view, a).unwrap().allocation,
        Size2::new(60.0, 30.0)
    );
    // The child of an assigned cell is larger than its room, and the clip is the room.
    let clip = slots.slot(&view, b).unwrap().clip;
    assert_eq!(clip.bounds().unwrap().size, Size2::new(20.0, 20.0));
}

#[test]
fn slots_off_screen_wait_and_slots_of_hidden_items_end() {
    let (mut snap, a, _) = two_cards();
    let mut view = mounted(&snap);
    let mut slots = Slots::new(0, SlotSettings::default());
    slots.refresh(&view, &[SlotWish::new(a)], &mut |_: &SlotAsk| {
        content("page")
    });
    let held = slots.slot(&view, a).unwrap().slot;
    view.set_camera(Camera::flat(Vec2::new(-5_000.0, 0.0), 1.0));
    show(&mut view, &snap);
    let mut asked = false;
    slots.refresh(&view, &[SlotWish::new(a)], &mut |_: &SlotAsk| {
        asked = true;
        content("page")
    });
    assert!(!asked && slots.accepts(held));

    snap.tables.items[a.0 as usize].as_mut().unwrap().visible = false;
    show(&mut view, &snap);
    let changes = slots.refresh(&view, &[SlotWish::new(a)], &mut |_: &SlotAsk| {
        content("page")
    });
    assert_eq!(changes.ended, [held]);
    assert_eq!(slots.route(&view, held, Vec2::ZERO), Route::Gone);
}

#[test]
fn a_new_epoch_shows_nothing_until_the_host_is_asked_again() {
    let (snap, a, _) = two_cards();
    let mut view = mounted(&snap);
    let mut slots = Slots::new(0, SlotSettings::default());
    slots.refresh(&view, &[SlotWish::new(a)], &mut |_: &SlotAsk| {
        content("old")
    });
    let held = slots.slot(&view, a).unwrap().slot;
    view.present(&ViewInput::new(SceneEpoch(2), Revision(1), &snap.tables));
    assert_eq!(slots.content(&view, a), None);
    assert_eq!(slots.route(&view, held, Vec2::ZERO), Route::Gone);
    let changes = slots.refresh(&view, &[SlotWish::new(a)], &mut |_: &SlotAsk| {
        content("new")
    });
    assert_eq!(changes.ended, [held]);
    assert!(!slots.take_measure(held, Size2::new(1.0, 1.0)));
    assert_eq!(slots.content(&view, a), Some(&"new".to_owned()));
}

#[test]
fn pending_content_keeps_what_was_there_and_ends_a_refusal() {
    let (snap, a, _) = two_cards();
    let view = mounted(&snap);
    let mut slots = Slots::new(0, SlotSettings::default());
    let mut ask = |answer: SlotAnswer<String>| {
        slots.refresh(&view, &[SlotWish::new(a)], &mut |_: &SlotAsk| {
            answer.clone()
        });
        (slots.content(&view, a).cloned(), slots.refusal(a))
    };
    assert_eq!(ask(SlotAnswer::Pending), (None, None));
    assert_eq!(ask(content("page")), (Some("page".into()), None));
    assert_eq!(ask(SlotAnswer::Pending), (Some("page".into()), None));
    let denied = SlotAnswer::Refused(Refusal::Denied);
    assert_eq!(ask(denied), (None, Some(Refusal::Denied)));
    assert_eq!(
        ask(SlotAnswer::Pending),
        (None, None),
        "the old page does not return"
    );
}
