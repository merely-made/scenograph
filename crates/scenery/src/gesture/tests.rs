use sceno::{Footprint, InstanceId, Rect, Region, Scene, Size2};
use scenotime::{Revision, SceneEpoch, SceneTables};

use super::*;
use crate::refs::ViewId;
use crate::slots::NoSlots;
use crate::test_scenes::{SceneBuilder, tables};
use crate::view::{ViewInput, ViewSettings};

mod keys;
mod nested;
mod script;

const SIZE: Size2 = Size2 { w: 400.0, h: 300.0 };

fn down(button: Button, x: f32, y: f32, held: Modifiers) -> Input {
    Input::Down {
        pointer: 1,
        kind: PointerKind::Mouse,
        button,
        at: Vec2::new(x, y),
        held,
        time: 0,
    }
}

fn to(x: f32, y: f32) -> Input {
    Input::Move {
        pointer: 1,
        at: Vec2::new(x, y),
        held: Modifiers::NONE,
    }
}

fn up(x: f32, y: f32) -> Input {
    Input::Up {
        pointer: 1,
        at: Vec2::new(x, y),
        held: Modifiers::NONE,
        time: 50,
    }
}

fn finger(pointer: u64, x: f32, y: f32) -> Input {
    Input::Down {
        pointer,
        kind: PointerKind::Touch,
        button: Button::Left,
        at: Vec2::new(x, y),
        held: Modifiers::NONE,
        time: 0,
    }
}

/// Two linked cards at (100, 100) and (200, 100). The first also links to itself.
struct Stage {
    tables: SceneTables,
    view: SceneView,
    gestures: Gestures,
    a: InstanceId,
    b: InstanceId,
}

impl Stage {
    fn new(settings: GestureSettings) -> Self {
        let mut scene = SceneBuilder::new();
        let a = scene.card("a", 100.0, 100.0);
        let b = scene.card("b", 200.0, 100.0);
        scene.link(a, b);
        scene.link(a, a);
        let tables = tables(scene.build());
        let mut stage = Self {
            view: SceneView::new(ViewId(1), SIZE, ViewSettings::default()),
            tables,
            gestures: Gestures::new(settings),
            a,
            b,
        };
        stage.present();
        stage
    }

    fn present(&mut self) {
        let input = ViewInput::new(SceneEpoch(1), Revision(1), &self.tables);
        self.view.present(&input);
    }

    /// Sends one input and applies the camera, as every host does.
    fn send(&mut self, input: Input) -> Handled {
        let stamp = self.view.stamp();
        let handled = self
            .gestures
            .handle(stamp, &input, &self.view, &NoSlots)
            .unwrap();
        for request in &handled.requests {
            if let ViewRequest::Camera(camera) = request {
                self.view.set_camera(*camera);
            }
        }
        self.present();
        handled
    }

    fn ask(&mut self, inputs: impl IntoIterator<Item = Input>) -> Vec<ViewRequest> {
        let sent = inputs.into_iter().map(|input| self.send(input).requests);
        sent.collect::<Vec<_>>().concat()
    }

    fn item(&self, id: InstanceId) -> Target {
        Target::Item(self.view.item_ref(id))
    }

    fn select(&self, id: InstanceId, mode: SelectMode) -> ViewRequest {
        ViewRequest::Select {
            target: self.item(id),
            mode,
        }
    }
}

fn plain() -> Stage {
    Stage::new(GestureSettings::default())
}

#[test]
fn a_click_selects_and_a_second_opens() {
    let mut stage = plain();
    let click = [
        down(Button::Left, 100.0, 100.0, Modifiers::NONE),
        up(103.0, 100.0),
    ];
    let selected = stage.select(stage.a, SelectMode::Replace);
    assert_eq!(stage.ask(click), [selected]);
    let opened = ViewRequest::Activate(stage.item(stage.a));
    assert_eq!(stage.ask(click), [selected, opened]);
    assert_eq!(stage.ask(click), [selected], "a third begins again");

    let shifted = down(Button::Left, 200.0, 100.0, Modifiers::SHIFT);
    let toggled = stage.select(stage.b, SelectMode::Toggle);
    assert_eq!(stage.ask([shifted, up(200.0, 100.0)]), [toggled]);
}

#[test]
fn bare_ground_clears_and_a_link_is_picked_on_the_click() {
    let mut stage = plain();
    let at = Vec2::new(300.0, 250.0);
    let click = |x, y, held| [down(Button::Left, x, y, held), up(x, y)];
    let cleared = ViewRequest::Select {
        target: Target::Ground(at),
        mode: SelectMode::Replace,
    };
    assert_eq!(stage.ask(click(at.x, at.y, Modifiers::NONE)), [cleared]);
    assert!(stage.ask(click(at.x, at.y, Modifiers::SHIFT)).is_empty());
    let requests = stage.ask(click(150.0, 103.0, Modifiers::NONE));
    assert!(matches!(
        requests[..],
        [ViewRequest::Select {
            target: Target::Link(_),
            ..
        }]
    ));
    assert!(stage.ask(click(150.0, 103.0, Modifiers::SHIFT)).is_empty());
    // A drag that begins on a link pans, as from bare ground.
    let drag = stage.ask([
        down(Button::Left, 150.0, 103.0, Modifiers::NONE),
        to(150.0, 143.0),
    ]);
    assert!(matches!(drag[..], [ViewRequest::Camera(camera)] if camera.offset.y == 40.0));
}

#[test]
fn a_loop_answers_before_its_item_unless_shift_is_held() {
    let mut stage = plain();
    let (at, _) = stage.view.links()[1].along(0.03).unwrap();
    let press = |held| {
        [
            down(Button::Left, at.x, at.y + 2.0, held),
            up(at.x, at.y + 2.0),
        ]
    };
    let plain = stage.ask(press(Modifiers::NONE));
    assert!(matches!(
        plain[..],
        [ViewRequest::Select {
            target: Target::Link(_),
            ..
        }]
    ));
    let shifted = stage.select(stage.a, SelectMode::Toggle);
    assert_eq!(stage.ask(press(Modifiers::SHIFT)), [shifted]);
}

#[test]
fn dragging_an_item_moves_it_and_dragging_ground_pans_and_glides() {
    let mut stage = plain();
    let item = stage.view.item_ref(stage.a);
    let requests = stage.ask([
        down(Button::Left, 105.0, 100.0, Modifiers::NONE),
        to(108.0, 100.0),
        to(125.0, 110.0),
        up(130.0, 110.0),
    ]);
    let moved = |x, y| ViewRequest::Move {
        item,
        to: Vec2::new(x, y),
    };
    assert_eq!(
        requests,
        [
            ViewRequest::BeginMove(item),
            moved(125.0, 110.0),
            moved(130.0, 110.0),
            ViewRequest::EndMove(item)
        ]
    );
    stage.ask([
        down(Button::Left, 300.0, 200.0, Modifiers::NONE),
        to(302.0, 201.0),
        to(310.0, 200.0),
        to(330.0, 190.0),
        up(330.0, 190.0),
    ]);
    assert_eq!(stage.view.camera().offset, Vec2::new(30.0, -10.0));
    assert!(stage.gestures.is_gliding());
    let velocity = stage.gestures.glide_velocity();
    stage.gestures.stop_glide();
    assert!(!stage.gestures.is_gliding());
    stage.gestures.restore_glide(velocity);
    let mut frames = 0;
    while let Some(ViewRequest::Camera(camera)) = stage.gestures.step(&stage.view) {
        stage.view.set_camera(camera);
        frames += 1;
    }
    assert!(frames > 10);
    // The last step was (20, -10), and a glide runs its reach of 1 / (1 - 0.85).
    assert!((stage.view.camera().offset.x - (30.0 + 20.0 / 0.15)).abs() < 0.5);
}

#[test]
fn a_refused_move_makes_the_rest_of_the_press_do_nothing() {
    let mut stage = plain();
    let item = stage.view.item_ref(stage.a);
    stage.send(down(Button::Left, 100.0, 100.0, Modifiers::NONE));
    let first = stage.send(to(120.0, 100.0));
    assert_eq!(first.requests[0], ViewRequest::BeginMove(item));
    stage.gestures.refuse_move();
    let rest = stage.ask([to(140.0, 100.0), up(140.0, 100.0)]);
    assert!(rest.is_empty(), "{rest:?}");
}

#[test]
fn an_item_that_goes_away_mid_drag_cancels_once() {
    let mut stage = plain();
    let item = stage.view.item_ref(stage.a);
    stage.ask([
        down(Button::Left, 100.0, 100.0, Modifiers::NONE),
        to(120.0, 100.0),
    ]);
    stage.tables.items[stage.a.0 as usize] = None;
    stage.present();
    let rest = stage.ask([to(140.0, 100.0), to(150.0, 100.0), up(150.0, 100.0)]);
    assert_eq!(rest, [ViewRequest::CancelMove(item)]);
    // Gone between press and release, a click selects nothing.
    let mut stage = plain();
    stage.send(down(Button::Left, 100.0, 100.0, Modifiers::NONE));
    stage.tables.items[stage.a.0 as usize] = None;
    stage.present();
    assert!(stage.send(up(100.0, 100.0)).requests.is_empty());
}

#[test]
fn an_item_reordered_mid_press_stays_the_one_released() {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 100.0, 100.0);
    let b = scene.card("b", 104.0, 100.0);
    let mut stage = plain();
    stage.tables = tables(scene.build());
    (stage.a, stage.b) = (a, b);
    stage.present();
    stage.send(down(Button::Left, 102.0, 100.0, Modifiers::NONE));
    stage.tables.item_order[a.0 as usize] = Some(9);
    stage.present();
    assert_eq!(stage.view.item_at(Vec2::new(102.0, 100.0)), Some(a));
    let chosen = stage.select(b, SelectMode::Replace);
    assert_eq!(stage.send(up(102.0, 100.0)).requests, [chosen]);
}

#[test]
fn the_other_buttons_and_keys_do_what_the_map_does() {
    let mut stage = plain();
    let rect = Rect::new(Vec2::new(50.0, 60.0), Size2::new(100.0, 80.0));
    let marquee = |phase| ViewRequest::Marquee {
        rect,
        mode: SelectMode::Replace,
        phase,
    };
    let drag = [
        down(Button::Right, 150.0, 140.0, Modifiers::NONE),
        to(50.0, 60.0),
    ];
    assert_eq!(stage.ask(drag), [marquee(Phase::Going)]);
    assert_eq!(stage.send(up(50.0, 60.0)).requests, [marquee(Phase::Done)]);
    stage.ask(drag);
    let lost = stage.send(Input::Cancel { pointer: 1 });
    assert_eq!(lost.requests, [marquee(Phase::Cancelled)]);
    let menu = ViewRequest::Context {
        target: stage.item(stage.a),
        at: Vec2::new(100.0, 100.0),
    };
    let click = [
        down(Button::Right, 100.0, 100.0, Modifiers::NONE),
        up(100.0, 100.0),
    ];
    assert_eq!(stage.ask(click), [menu]);

    stage.ask([
        down(Button::Middle, 100.0, 100.0, Modifiers::NONE),
        to(90.0, 130.0),
        up(90.0, 130.0),
    ]);
    assert_eq!(stage.view.camera().offset, Vec2::new(-10.0, 30.0));
    stage.ask([
        down(Button::Left, 100.0, 100.0, Modifiers::ALT),
        to(120.0, 150.0),
        up(120.0, 150.0),
    ]);
    let camera = stage.view.camera();
    assert!((camera.yaw - 20.0 * 0.005).abs() < 1e-6);
    assert!((camera.tilt - (1.0 - 50.0 * 0.004)).abs() < 1e-6);
    assert_eq!(
        camera.offset,
        Vec2::new(-10.0, 30.0),
        "about the scene's origin"
    );
}

#[test]
fn the_wheel_zooms_about_the_pointer_or_is_left_to_the_page() {
    let at = Vec2::new(200.0, 150.0);
    let wheel = |dy, held| Input::Wheel {
        at,
        delta: Vec2::new(0.0, dy),
        held,
    };
    let mut stage = plain();
    let under = stage.view.camera().to_world(at);
    assert!(stage.send(wheel(-40.0, Modifiers::NONE)).used);
    let camera = stage.view.camera();
    assert!((camera.zoom - 1.15).abs() < 1e-6);
    let still = camera.to_screen(under);
    assert!((still.x - at.x).abs() < 0.01 && (still.y - at.y).abs() < 0.01);
    stage.send(wheel(-4_000.0, Modifiers::NONE));
    assert_eq!(stage.view.camera().zoom, 8.0);
    stage.send(wheel(40_000.0, Modifiers::NONE));
    assert_eq!(stage.view.camera().zoom, 0.1);
    stage.gestures.set_fitted_zoom(Some(0.02));
    stage.send(wheel(40_000.0, Modifiers::NONE));
    assert_eq!(
        stage.view.camera().zoom,
        0.02,
        "a wide scene may go further out"
    );

    let mut settings = GestureSettings::default();
    settings.wheel.plain = WheelUse::Page;
    let mut stage = Stage::new(settings);
    assert_eq!(
        stage.send(wheel(-40.0, Modifiers::NONE)),
        Handled::default()
    );
    let ctrl = Modifiers {
        ctrl: true,
        ..Modifiers::NONE
    };
    assert!(stage.send(wheel(-40.0, ctrl)).used);
    assert!(stage.view.camera().zoom > 1.0);
}

#[test]
fn fingers_scroll_the_page_move_an_item_or_pinch() {
    let mut stage = plain();
    assert!(
        !stage.send(finger(1, 300.0, 200.0)).used,
        "bare ground is the page's"
    );
    assert!(!stage.send(to(300.0, 150.0)).used);
    assert!(!stage.send(up(300.0, 150.0)).used);
    let item = stage.view.item_ref(stage.a);
    assert!(stage.send(finger(1, 100.0, 100.0)).used);
    assert_eq!(
        stage.send(to(130.0, 100.0)).requests[0],
        ViewRequest::BeginMove(item)
    );
    // A second finger takes over: the move is called off and both fingers steer.
    assert_eq!(
        stage.send(finger(2, 230.0, 100.0)).requests,
        [ViewRequest::CancelMove(item)]
    );
    let held = stage.view.camera().to_world(Vec2::new(180.0, 100.0));
    stage.send(Input::Move {
        pointer: 2,
        at: Vec2::new(330.0, 100.0),
        held: Modifiers::NONE,
    });
    let camera = stage.view.camera();
    assert!((camera.zoom - 2.0).abs() < 1e-5);
    let centre = camera.to_screen(held);
    assert!((centre.x - 230.0).abs() < 0.01 && (centre.y - 100.0).abs() < 0.01);
    // The finger that stays down does not start dragging.
    assert!(stage.send(up(130.0, 100.0)).requests.is_empty());
    let last = Input::Move {
        pointer: 2,
        at: Vec2::new(10.0, 10.0),
        held: Modifiers::NONE,
    };
    assert!(stage.send(last).requests.is_empty());
}

#[test]
fn a_tap_on_bare_ground_still_clears_and_a_long_one_asks_for_the_menu() {
    let mut stage = plain();
    let tap = stage.ask([finger(1, 300.0, 200.0), up(301.0, 200.0)]);
    assert!(matches!(
        tap[..],
        [ViewRequest::Select {
            target: Target::Ground(_),
            ..
        }]
    ));
    let mut stage = Stage::new(GestureSettings {
        touch_hold: Some(500),
        ..GestureSettings::default()
    });
    let lift = |time| Input::Up {
        pointer: 1,
        at: Vec2::new(100.0, 100.0),
        held: Modifiers::NONE,
        time,
    };
    let quick = stage.ask([finger(1, 100.0, 100.0), lift(499)]);
    assert!(matches!(quick[..], [ViewRequest::Select { .. }]));
    let long = stage.ask([finger(1, 100.0, 100.0), lift(500)]);
    assert!(matches!(long[..], [ViewRequest::Context { .. }]));
}

#[test]
fn settings_change_what_input_asks_for() {
    let drag = [
        down(Button::Left, 100.0, 100.0, Modifiers::NONE),
        to(106.0, 100.0),
        up(106.0, 100.0),
    ];
    let mut usual = plain();
    assert!(matches!(usual.ask(drag)[0], ViewRequest::BeginMove(_)));

    let settings = GestureSettings {
        click_slop: 10.0,
        ..GestureSettings::default()
    };
    let mut loose = Stage::new(settings);
    assert!(matches!(loose.ask(drag)[..], [ViewRequest::Select { .. }]));

    let mut settings = GestureSettings::default();
    settings.bindings.insert(
        0,
        Binding {
            button: Button::Left,
            held: Modifiers::NONE,
            on: vec![TargetKind::Item],
            drag: DragAction::Marquee(SelectMode::Toggle),
            click: ClickAction::Context,
        },
    );
    let mut bound = Stage::new(settings);
    assert!(matches!(bound.ask(drag)[0], ViewRequest::Marquee { .. }));

    let settings = GestureSettings {
        touch_ground: TouchGround::Pan,
        ..GestureSettings::default()
    };
    let mut touch = Stage::new(settings);
    assert!(touch.send(finger(1, 300.0, 200.0)).used);
    assert!(matches!(
        touch.send(to(320.0, 200.0)).requests[..],
        [ViewRequest::Camera(_)]
    ));

    let settings = GestureSettings {
        move_hold: MoveHold::Grab,
        ..GestureSettings::default()
    };
    let mut grab = Stage::new(settings);
    let requests = grab.ask([
        down(Button::Left, 105.0, 95.0, Modifiers::NONE),
        to(125.0, 95.0),
    ]);
    assert!(matches!(requests[1], ViewRequest::Move { to, .. } if to == Vec2::new(120.0, 100.0)));

    let json = serde_json::to_string(&GestureSettings::default()).unwrap();
    let read: GestureSettings = serde_json::from_str(&json).unwrap();
    assert_eq!(read, GestureSettings::default());
}

#[test]
fn input_for_an_earlier_frame_asks_for_nothing() {
    let mut stage = plain();
    let old = stage.view.stamp();
    stage.present();
    let press = down(Button::Left, 100.0, 100.0, Modifiers::NONE);
    let stale = stage.gestures.handle(old, &press, &stage.view, &NoSlots);
    assert_eq!(stale.unwrap_err().given, old);
    assert!(!stage.gestures.is_pressed());
    assert!(
        !stage.send(up(100.0, 100.0)).used,
        "there was no press to release"
    );
}

#[test]
fn a_region_answers_only_where_the_settings_name_it() {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 100.0, 100.0);
    scene.scene.regions.push(Region {
        members: vec![a],
        space: Scene::WORLD,
        contour: Some(Footprint::Circle { radius: 60.0 }),
        label: None,
        confidence: 1.0,
    });
    let mut stage = plain();
    stage.tables = tables(scene.build());
    stage.present();
    let click = [
        down(Button::Left, 20.0, 10.0, Modifiers::NONE),
        up(20.0, 10.0),
    ];
    assert!(matches!(
        stage.ask(click)[..],
        [ViewRequest::Select {
            target: Target::Ground(_),
            ..
        }]
    ));
    let mut settings = GestureSettings::default();
    settings.hit[1].kinds.push(HitKind::Region);
    stage.gestures.set_settings(settings);
    assert!(matches!(
        stage.ask(click)[..],
        [ViewRequest::Select {
            target: Target::Region(_),
            ..
        }]
    ));
}
