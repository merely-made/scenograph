//! Documents in scenes, scenes in documents, and a scene in a document on another scene.

use std::collections::HashMap;

use super::*;
use crate::camera::Camera;
use crate::slots::{Refusal, SlotAnswer, SlotAsk, SlotSettings, SlotWish, Slots};

/// A page that scrolls, and may hold a scene somewhere down its length.
#[derive(Default)]
struct Page {
    scroll: f32,
    longest: f32,
    inner: Option<(Rect, Box<Mount>)>,
    heard: Vec<ChildEvent>,
}

/// A mounted scene with a page in some of its items.
struct Mount {
    tables: SceneTables,
    view: SceneView,
    gestures: Gestures,
    slots: Slots<()>,
    pages: HashMap<InstanceId, Page>,
    denied: Option<InstanceId>,
    asked: Vec<ViewRequest>,
}

impl Page {
    fn long(longest: f32) -> Self {
        Self {
            longest,
            ..Self::default()
        }
    }

    /// Takes an event and says whether it used it.
    fn take(&mut self, event: ChildEvent) -> bool {
        self.heard.push(event);
        let ChildEvent::Input(input) = event else {
            if let Some((_, inner)) = &mut self.inner {
                inner.gestures.cancel();
            }
            return true;
        };
        let scroll = self.scroll;
        if let Some((rect, inner)) = &mut self.inner {
            let shift = |at: Vec2| Vec2::new(at.x - rect.origin.x, at.y + scroll - rect.origin.y);
            let mut own = input;
            let mut over = inner.gestures.is_pressed() || matches!(input, Input::Key { .. });
            match &mut own {
                Input::Down { at, .. }
                | Input::Move { at, .. }
                | Input::Up { at, .. }
                | Input::Wheel { at, .. } => {
                    *at = shift(*at);
                    over |= crate::geometry::rect_contains(Rect::new(Vec2::ZERO, rect.size), *at);
                },
                Input::Cancel { .. } | Input::Key { .. } => {},
            }
            if over && inner.send(own) {
                return true;
            }
        }
        match input {
            Input::Wheel { delta, .. } => {
                let next = (self.scroll + delta.y).clamp(0.0, self.longest);
                let moved = next != self.scroll;
                self.scroll = next;
                moved
            },
            Input::Key { .. } => false,
            _ => true,
        }
    }
}

impl Mount {
    fn new(depth: u8, size: Size2, scene: SceneBuilder, settings: GestureSettings) -> Self {
        Self {
            tables: tables(scene.build()),
            view: SceneView::new(ViewId::mint(), size, ViewSettings::default()),
            gestures: Gestures::new(settings),
            slots: Slots::new(depth, SlotSettings::default()),
            pages: HashMap::new(),
            denied: None,
            asked: Vec::new(),
        }
        .shown()
    }

    fn shown(mut self) -> Self {
        self.frame();
        self
    }

    fn frame(&mut self) {
        let input = ViewInput::new(SceneEpoch(1), Revision(1), &self.tables);
        self.view.present(&input);
        let wishes: Vec<SlotWish> = self.pages.keys().map(|&id| SlotWish::new(id)).collect();
        let (denied, pages) = (self.denied, &mut self.pages);
        let mut host = |ask: &SlotAsk| {
            if denied == Some(ask.slot.item.id) {
                return SlotAnswer::Refused(Refusal::Withdrawn);
            }
            let page = pages.get_mut(&ask.slot.item.id).unwrap();
            if let Some((_, inner)) = &mut page.inner {
                assert_eq!(inner.slots.depth(), ask.depth + 1);
                inner.gestures.set_scale(ask.scale);
                inner.frame();
            }
            SlotAnswer::Content {
                content: (),
                measured: None,
            }
        };
        self.slots.refresh(&self.view, &wishes, &mut host);
    }

    fn send(&mut self, input: Input) -> bool {
        let stamp = self.view.stamp();
        let handled = self
            .gestures
            .handle(stamp, &input, &self.view, &self.slots)
            .unwrap();
        let mut used = handled.used;
        let mut requests = handled.requests;
        if let [ViewRequest::Child { slot, event }] = requests[..] {
            let page = self.pages.get_mut(&slot.item.id).unwrap();
            let taken = page.take(event);
            if !taken && matches!(event, ChildEvent::Input(_)) {
                let own = self.gestures.unhandled(&input, &self.view, &self.slots);
                used = own.used;
                requests.extend(own.requests);
            }
        }
        for request in &requests {
            if let ViewRequest::Camera(camera) = request {
                self.view.set_camera(*camera);
            }
        }
        self.asked.extend(requests);
        self.frame();
        used
    }

    fn take_asked(&mut self) -> Vec<ViewRequest> {
        std::mem::take(&mut self.asked)
    }
}

fn wheel(x: f32, y: f32, dy: f32) -> Input {
    Input::Wheel {
        at: Vec2::new(x, y),
        delta: Vec2::new(0.0, dy),
        held: Modifiers::NONE,
    }
}

fn key(key: Key) -> Input {
    Input::Key {
        key,
        held: Modifiers::NONE,
    }
}

/// A large card with a page at (200, 150), and a plain card beside it.
fn outer(page: Page) -> (Mount, InstanceId, InstanceId) {
    let mut scene = SceneBuilder::new();
    let size = Size2::new(160.0, 120.0);
    let holder = scene.item("holder", Footprint::Rect { size }, 200.0, 150.0);
    let beside = scene.card("beside", 340.0, 150.0);
    let mut mount = Mount::new(0, SIZE, scene, GestureSettings::default());
    mount.pages.insert(holder, page);
    mount.frame();
    (mount, holder, beside)
}

/// A page holding a scene of two cards, 300 units down.
fn page_with_scene() -> (Page, InstanceId, InstanceId) {
    let mut scene = SceneBuilder::new();
    let a = scene.card("inner a", 30.0, 30.0);
    let b = scene.card("inner b", 90.0, 30.0);
    let settings = GestureSettings {
        wrap: false,
        ..GestureSettings::default()
    };
    let size = Size2::new(120.0, 60.0);
    let inner = Mount::new(1, size, scene, settings);
    let rect = Rect::new(Vec2::new(10.0, 300.0), size);
    let page = Page {
        inner: Some((rect, Box::new(inner))),
        ..Page::long(400.0)
    };
    (page, a, b)
}

#[test]
fn a_page_scrolls_to_its_end_and_then_the_scene_zooms() {
    let (mut mount, holder, _) = outer(Page::long(100.0));
    for expected in [60.0, 100.0] {
        mount.send(wheel(200.0, 150.0, 60.0));
        assert_eq!(mount.pages[&holder].scroll, expected);
        assert_eq!(
            mount.view.camera(),
            Camera::default(),
            "the scene keeps still"
        );
    }
    assert!(mount.send(wheel(200.0, 150.0, 60.0)));
    assert!(
        mount.view.camera().zoom < 1.0,
        "the page had no more to scroll"
    );
    assert_eq!(mount.pages[&holder].scroll, 100.0);
    mount.send(wheel(390.0, 10.0, -60.0));
    assert_eq!(
        mount.pages[&holder].scroll, 100.0,
        "bare ground never scrolls it"
    );
}

#[test]
fn a_drag_begun_in_a_page_stays_the_pages_beyond_its_edge() {
    let (mut mount, holder, _) = outer(Page::long(100.0));
    mount
        .view
        .set_camera(Camera::flat(Vec2::new(-200.0, -150.0), 2.0));
    mount.frame();
    // The page's top left corner is at (40, 30) on screen, at twice its size.
    mount.send(down(Button::Left, 60.0, 50.0, Modifiers::NONE));
    mount.send(to(20.0, 250.0));
    mount.send(up(20.0, 290.0));
    let places: Vec<Vec2> = mount.pages[&holder]
        .heard
        .iter()
        .filter_map(|event| match event {
            ChildEvent::Input(
                Input::Down { at, .. } | Input::Move { at, .. } | Input::Up { at, .. },
            ) => Some(*at),
            _ => None,
        })
        .collect();
    let expected = [
        Vec2::new(10.0, 10.0),
        Vec2::new(-10.0, 110.0),
        Vec2::new(-10.0, 130.0),
    ];
    assert_eq!(places, expected);
    assert!(!mount.gestures.is_pressed());
}

#[test]
fn a_page_withdrawn_mid_drag_hears_nothing_more() {
    let (mut mount, holder, _) = outer(Page::long(100.0));
    mount.send(down(Button::Left, 200.0, 150.0, Modifiers::NONE));
    mount.send(to(210.0, 150.0));
    assert_eq!(mount.pages[&holder].heard.len(), 2, "allowed input arrives");
    mount.denied = Some(holder);
    mount.frame();
    mount.take_asked();
    for input in [to(220.0, 150.0), to(230.0, 150.0), up(230.0, 150.0)] {
        mount.send(input);
    }
    mount.send(wheel(200.0, 150.0, 60.0));
    assert_eq!(mount.pages[&holder].heard.len(), 2);
    assert_eq!(mount.pages[&holder].scroll, 0.0);
    // The item is still there, and a press on it is the scene's own again.
    let asked = mount.take_asked();
    assert!(asked.iter().all(|r| matches!(r, ViewRequest::Camera(_))));
    mount.send(Input::Cancel { pointer: 1 });
    let at = mount.view.item(holder).unwrap().centre();
    mount.send(down(Button::Left, at.x, at.y, Modifiers::NONE));
    mount.send(up(at.x, at.y));
    assert!(matches!(
        mount.take_asked()[..],
        [ViewRequest::Select { .. }]
    ));
}

#[test]
fn a_page_whose_item_goes_away_is_told_once() {
    let (mut mount, holder, _) = outer(Page::long(100.0));
    mount.send(down(Button::Left, 200.0, 150.0, Modifiers::NONE));
    mount.tables.items[holder.0 as usize] = None;
    mount.frame();
    for input in [to(220.0, 150.0), to(230.0, 150.0), up(230.0, 150.0)] {
        mount.send(input);
    }
    let heard = &mount.pages[&holder].heard;
    assert_eq!(heard[1..], [ChildEvent::Cancel]);
}

#[test]
fn a_page_moved_to_a_new_binding_does_not_get_the_old_drag() {
    let (mut mount, holder, _) = outer(Page::long(100.0));
    mount.send(down(Button::Left, 200.0, 150.0, Modifiers::NONE));
    mount.denied = Some(holder);
    mount.frame();
    mount.denied = None;
    mount.frame();
    mount.send(to(220.0, 150.0));
    let heard = &mount.pages[&holder].heard;
    assert_eq!(
        heard[1..],
        [ChildEvent::Cancel],
        "the drag ended with its binding"
    );
}

#[test]
fn a_scene_in_a_page_on_a_scene_is_clicked_where_it_is_shown() {
    let (page, inner_a, inner_b) = page_with_scene();
    let (mut mount, holder, _) = outer(page);
    mount
        .view
        .set_camera(Camera::flat(Vec2::new(-200.0, -150.0), 2.0));
    mount.frame();
    for _ in 0..4 {
        mount.send(wheel(200.0, 60.0, 70.0));
    }
    assert_eq!(mount.pages[&holder].scroll, 280.0);
    // Down the page: 300 + 30 - 280 = 50, so 30 + 50 * 2 = 130 on screen. Across: the scene
    // begins at 10, so its cards are at 40 + (10 + 30) * 2 = 120 and 240.
    for (x, expected) in [(120.0, inner_a), (240.0, inner_b)] {
        mount.send(down(Button::Left, x, 130.0, Modifiers::NONE));
        mount.send(up(x, 130.0));
        let (_, inner) = mount
            .pages
            .get_mut(&holder)
            .unwrap()
            .inner
            .as_mut()
            .unwrap();
        let asked = inner.take_asked();
        assert!(
            matches!(asked[..], [ViewRequest::Select { target: Target::Item(item), .. }]
                if item.id == expected && item.view == inner.view.id()),
            "{asked:?}"
        );
    }
    let own = mount.take_asked();
    assert!(own.iter().all(|r| matches!(r, ViewRequest::Child { .. })));
    // The slop is in screen units: five of them are two and a half here, and still a drag.
    mount.send(down(Button::Left, 120.0, 130.0, Modifiers::NONE));
    mount.send(to(125.0, 130.0));
    let (_, inner) = mount
        .pages
        .get_mut(&holder)
        .unwrap()
        .inner
        .as_mut()
        .unwrap();
    assert!(matches!(inner.take_asked()[0], ViewRequest::BeginMove(_)));
}

#[test]
fn the_keyboard_goes_into_a_page_through_it_and_out() {
    let (page, inner_a, inner_b) = page_with_scene();
    let (mut mount, holder, beside) = outer(page);
    let focus = |mount: &Mount| mount.gestures.focus().and_then(|t| t.item()).map(|i| i.id);
    let inner_focus = |mount: &Mount| {
        let (_, inner) = mount.pages[&holder].inner.as_ref().unwrap();
        inner.gestures.focus().and_then(|t| t.item()).map(|i| i.id)
    };
    mount.send(key(Key::Next));
    assert_eq!(focus(&mount), Some(holder));
    mount.send(key(Key::Activate));
    assert!(mount.gestures.entered().is_some());
    for expected in [inner_a, inner_b] {
        mount.send(key(Key::Next));
        assert_eq!(
            (focus(&mount), inner_focus(&mount)),
            (Some(holder), Some(expected))
        );
    }
    mount.take_asked();
    mount.send(key(Key::Next));
    assert_eq!(focus(&mount), Some(beside), "past the last stop inside");
    assert_eq!(mount.gestures.entered(), None);
    assert!(matches!(
        mount.take_asked()[..],
        [
            ViewRequest::Child { .. },
            ViewRequest::LeaveChild(_),
            ViewRequest::Focus(_)
        ]
    ));
    // Escape leaves from anywhere inside, and a withdrawn page gives the keyboard back.
    for withdraw in [false, true] {
        mount
            .gestures
            .set_focus(Some(Target::Item(mount.view.item_ref(holder))));
        mount.send(key(Key::Activate));
        assert!(mount.gestures.entered().is_some());
        let before = mount.pages[&holder].heard.len();
        if withdraw {
            mount.denied = Some(holder);
            mount.frame();
        }
        mount.send(key(if withdraw { Key::Next } else { Key::Escape }));
        assert_eq!(mount.gestures.entered(), None);
        let heard = mount.pages[&holder].heard.len() - before;
        assert_eq!(heard, usize::from(!withdraw));
    }
}

#[test]
fn children_can_be_left_out_or_wait_to_be_entered() {
    for rule in [ChildRule::Never, ChildRule::Entered] {
        let (mut mount, holder, _) = outer(Page::long(100.0));
        mount.gestures.set_settings(GestureSettings {
            children: rule,
            ..GestureSettings::default()
        });
        let click = [
            down(Button::Left, 200.0, 150.0, Modifiers::NONE),
            up(200.0, 150.0),
        ];
        for input in click {
            mount.send(input);
        }
        assert!(mount.pages[&holder].heard.is_empty());
        assert!(matches!(
            mount.take_asked()[..],
            [ViewRequest::Select { .. }]
        ));
        mount.send(key(Key::Activate));
        let entered = mount.gestures.entered().is_some();
        assert!(entered);
        for input in click {
            mount.send(input);
        }
        let heard = mount.pages[&holder].heard.len();
        assert_eq!(heard, if rule == ChildRule::Entered { 2 } else { 0 });
    }
}

#[test]
fn a_page_that_loses_the_pointer_is_told_and_the_next_press_is_new() {
    let (mut mount, holder, _) = outer(Page::long(100.0));
    mount.send(down(Button::Left, 200.0, 150.0, Modifiers::NONE));
    mount.send(Input::Cancel { pointer: 1 });
    assert!(!mount.gestures.is_pressed());
    mount.send(to(220.0, 150.0));
    let heard = &mount.pages[&holder].heard;
    assert_eq!(heard[1..], [ChildEvent::Cancel], "nothing after it either");
    mount.send(down(Button::Left, 200.0, 150.0, Modifiers::NONE));
    let last = mount.pages[&holder].heard.last();
    assert!(matches!(last, Some(ChildEvent::Input(Input::Down { .. }))));
}
