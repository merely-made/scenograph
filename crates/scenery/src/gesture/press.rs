use sceno::Vec2;

use super::{
    Button, ChildEvent, ChildRule, ClickAction, DragAction, Gestures, Handled, Input, Modifiers,
    MoveHold, OrbitPivot, Phase, SelectMode, TargetKind, ViewRequest,
};
use crate::camera::Glide;
use crate::geometry::{length_of, rect_between};
use crate::refs::{ItemRef, Target};
use crate::slots::{Route, SlotRef, SlotRoutes};
use crate::view::SceneView;

/// A pointer that is down.
#[derive(Clone, Debug)]
pub(super) struct Press {
    pub(super) pointer: u64,
    state: State,
}

#[derive(Clone, Debug)]
enum State {
    /// Belongs to a child from the moment it went down.
    Child(SlotRef),
    Own(Own),
    /// Its item or slot went away, or the host refused it. The rest does nothing.
    Inert,
}

#[derive(Clone, Copy, Debug)]
struct Own {
    from: Vec2,
    last: Vec2,
    began: u64,
    target: Target,
    drag: DragAction,
    click: ClickAction,
    dragging: bool,
    /// From the pointer to the item's middle, in screen units.
    grab: Vec2,
}

impl Press {
    pub(super) fn refuse(&mut self) {
        self.state = State::Inert;
    }
}

impl Gestures {
    /// Target captured at press time, before the movement threshold.
    pub fn pressed_target(&self) -> Option<Target> {
        match &self.press.as_ref()?.state {
            State::Own(own) => Some(own.target),
            _ => None,
        }
    }

    /// The host can show a grabbing cursor without a second drag recognizer.
    pub fn is_panning(&self, pointer: u64) -> bool {
        matches!(&self.press, Some(Press { pointer: id, state: State::Own(own) })
            if *id == pointer && own.dragging && own.drag == DragAction::Pan)
    }

    /// Offers an input to the child it belongs to. `None` when it is the view's own.
    pub(super) fn child_input(
        &mut self,
        input: &Input,
        view: &SceneView,
        slots: &dyn SlotRoutes,
    ) -> Option<Handled> {
        match *input {
            Input::Down { at, .. } | Input::Wheel { at, .. } if self.press.is_none() => {
                let pointer = match input {
                    Input::Down { pointer, .. } => Some(*pointer),
                    _ => None,
                };
                let (slot, local) = slots.slot_at(view, at)?;
                let offered = match self.settings.children {
                    ChildRule::Always => true,
                    ChildRule::Entered => self.entered == Some(slot),
                    ChildRule::Never => false,
                };
                if !offered {
                    return None;
                }
                if let Some(pointer) = pointer {
                    self.glide = Glide::default();
                    self.press = Some(Press {
                        pointer,
                        state: State::Child(slot),
                    });
                }
                Some(to_child(slot, input, local))
            },
            Input::Move { pointer, at, .. } | Input::Up { pointer, at, .. } => {
                let slot = self.child_press(pointer)?;
                let ends = matches!(input, Input::Up { .. });
                let handled = match slots.route(view, slot, at) {
                    Route::Live(local) => to_child(slot, input, local),
                    Route::Refused => {
                        self.make_inert();
                        Handled::with(Vec::new())
                    },
                    Route::Gone => {
                        self.make_inert();
                        cancel_child(slot)
                    },
                };
                if ends {
                    self.press = None;
                }
                Some(handled)
            },
            Input::Cancel { pointer } => {
                let slot = self.child_press(pointer)?;
                self.press = None;
                Some(match slots.route(view, slot, Vec2::ZERO) {
                    Route::Refused => Handled::with(Vec::new()),
                    _ => cancel_child(slot),
                })
            },
            Input::Key { .. } => {
                let slot = self.entered?;
                match slots.route(view, slot, Vec2::ZERO) {
                    Route::Live(_) => Some(Handled::one(ViewRequest::Child {
                        slot,
                        event: ChildEvent::Input(*input),
                    })),
                    Route::Refused | Route::Gone => {
                        self.entered = None;
                        None
                    },
                }
            },
            _ => None,
        }
    }

    fn child_press(&self, pointer: u64) -> Option<SlotRef> {
        let press = self
            .press
            .as_ref()
            .filter(|press| press.pointer == pointer)?;
        match press.state {
            State::Child(slot) => Some(slot),
            _ => None,
        }
    }

    fn make_inert(&mut self) {
        if let Some(press) = &mut self.press {
            press.state = State::Inert;
        }
    }

    pub(super) fn press_down(&mut self, input: &Input, view: &SceneView) -> Handled {
        let Input::Down {
            pointer,
            button,
            at,
            held,
            time,
            ..
        } = *input
        else {
            return Handled::unused();
        };
        if self.press.is_some() {
            return Handled::with(Vec::new());
        }
        self.glide = Glide::default();
        let target = view.target_at(at, self.kinds(held));
        self.begin(pointer, button, at, held, time, target, view)
    }

    #[expect(clippy::too_many_arguments, reason = "one press, spelled out")]
    pub(super) fn begin(
        &mut self,
        pointer: u64,
        button: Button,
        at: Vec2,
        held: Modifiers,
        time: u64,
        target: Target,
        view: &SceneView,
    ) -> Handled {
        let is_loop = matches!(target, Target::Link(link)
            if view.links().iter().any(|shown| shown.relation == link.id && shown.is_loop()));
        let kind = TargetKind::of(&target, is_loop);
        let binding = self.settings.bindings.iter().find(|binding| {
            binding.button == button
                && held.hold(binding.held)
                && (binding.on.is_empty() || binding.on.contains(&kind))
        });
        let Some(binding) = binding else {
            return Handled::unused();
        };
        let middle = target
            .item()
            .and_then(|item| view.item(item.id))
            .and_then(|item| Some(item.foot(&view.projector()?)));
        self.press = Some(Press {
            pointer,
            state: State::Own(Own {
                from: at,
                last: at,
                began: time,
                target,
                drag: binding.drag,
                click: binding.click,
                dragging: false,
                grab: match (self.settings.move_hold, middle) {
                    (MoveHold::Grab, Some(middle)) => Vec2::new(middle.x - at.x, middle.y - at.y),
                    _ => Vec2::ZERO,
                },
            }),
        });
        Handled::with(Vec::new())
    }

    pub(super) fn press_move(
        &mut self,
        pointer: u64,
        at: Vec2,
        _held: Modifiers,
        view: &SceneView,
    ) -> Handled {
        let slop = self.settings.click_slop / self.scale;
        let Some(press) = self.press.as_mut().filter(|press| press.pointer == pointer) else {
            return Handled::unused();
        };
        let State::Own(own) = &mut press.state else {
            return Handled::with(Vec::new());
        };
        let mut requests = Vec::new();
        let last = std::mem::replace(&mut own.last, at);
        let starts = !own.dragging
            && (length_of(at.x - own.from.x, at.y - own.from.y) > slop
                || own.drag == DragAction::Orbit);
        // Slop delays a drag; it must not leave the canvas behind the hand.
        let previous = if starts { own.from } else { last };
        let step = Vec2::new(at.x - previous.x, at.y - previous.y);
        if starts {
            own.dragging = true;
            if let (DragAction::MoveItem, Target::Item(item)) = (own.drag, own.target)
                && is_shown(view, item)
            {
                requests.push(ViewRequest::BeginMove(item));
            }
        }
        if !own.dragging {
            return Handled::with(requests);
        }
        let mut camera = view.camera();
        match own.drag {
            DragAction::Nothing => {},
            DragAction::Pan => {
                camera.pan(step);
                self.glide.velocity = step;
                requests.push(ViewRequest::Camera(camera));
            },
            DragAction::Orbit => {
                let (turn, tip) = self.settings.orbit;
                let limits = &view.settings().limits;
                let tilt = limits.hold_tilt(camera.tilt - step.y * tip * self.scale);
                let pivot = match self.settings.orbit_pivot {
                    OrbitPivot::Origin => camera.offset,
                    OrbitPivot::Middle => Vec2::new(view.size().w * 0.5, view.size().h * 0.5),
                };
                camera.orbit_about(pivot, camera.yaw + step.x * turn * self.scale, tilt);
                requests.push(ViewRequest::Camera(camera));
            },
            DragAction::Marquee(mode) => requests.push(ViewRequest::Marquee {
                rect: rect_between(own.from, at),
                mode,
                phase: Phase::Going,
            }),
            DragAction::MoveItem => {
                let Target::Item(item) = own.target else {
                    return Handled::with(requests);
                };
                if is_shown(view, item) {
                    let foot = Vec2::new(at.x + own.grab.x, at.y + own.grab.y);
                    requests.push(ViewRequest::Move {
                        item,
                        to: camera.to_world(foot),
                    });
                } else {
                    press.state = State::Inert;
                    requests.push(ViewRequest::CancelMove(item));
                }
            },
        }
        Handled::with(requests)
    }

    pub(super) fn press_up(
        &mut self,
        pointer: u64,
        at: Vec2,
        held: Modifiers,
        time: u64,
        view: &SceneView,
    ) -> Handled {
        if self
            .press
            .as_ref()
            .is_none_or(|press| press.pointer != pointer)
        {
            return Handled::unused();
        }
        // A release may arrive further on than the last move.
        let mut requests = Vec::new();
        let moved = matches!(&self.press, Some(Press { state: State::Own(own), .. })
            if own.last != at);
        if moved {
            requests = self.press_move(pointer, at, held, view).requests;
        }
        let Some(Press {
            state: State::Own(own),
            ..
        }) = self.press.take()
        else {
            return Handled::with(requests);
        };
        if own.dragging {
            match (own.drag, own.target) {
                (DragAction::MoveItem, Target::Item(item)) => {
                    requests.push(if is_shown(view, item) {
                        ViewRequest::EndMove(item)
                    } else {
                        ViewRequest::CancelMove(item)
                    });
                },
                (DragAction::Marquee(mode), _) => {
                    requests.retain(|request| !matches!(request, ViewRequest::Marquee { .. }));
                    requests.push(ViewRequest::Marquee {
                        rect: rect_between(own.from, at),
                        mode,
                        phase: Phase::Done,
                    });
                },
                _ => {},
            }
        } else {
            requests.extend(self.click(own.target, own.click, at, time, view));
        }
        Handled::with(requests)
    }

    pub(super) fn click(
        &mut self,
        target: Target,
        action: ClickAction,
        at: Vec2,
        time: u64,
        view: &SceneView,
    ) -> Vec<ViewRequest> {
        if target.item().is_some_and(|item| !is_shown(view, item)) {
            return Vec::new();
        }
        let mut requests = Vec::new();
        match action {
            ClickAction::Nothing => return requests,
            ClickAction::Context => {
                requests.push(ViewRequest::Context { target, at });
                return requests;
            },
            ClickAction::Activate => requests.push(ViewRequest::Activate(target)),
            ClickAction::Select(mode) => {
                requests.push(ViewRequest::Select { target, mode });
                if mode == SelectMode::Replace && !target.is_ground() {
                    self.focus = Some(target);
                }
                let again = self.clicked.take().is_some_and(|(before, then)| {
                    before == target
                        && self
                            .settings
                            .double_click
                            .is_some_and(|within| time.saturating_sub(then) <= within)
                });
                if again && !target.is_ground() {
                    requests.push(ViewRequest::Activate(target));
                } else {
                    self.clicked = Some((target, time));
                }
            },
        }
        requests
    }

    /// How long the pointer has been down without dragging.
    pub(super) fn held_still(&self, pointer: u64, time: u64) -> Option<(u64, Target)> {
        match self.press.as_ref()? {
            Press {
                pointer: held,
                state: State::Own(own),
            } if *held == pointer && !own.dragging => {
                Some((time.saturating_sub(own.began), own.target))
            },
            _ => None,
        }
    }

    /// Ends the press without finishing what it was doing.
    pub(super) fn end_press(&mut self) -> Vec<ViewRequest> {
        let Some(press) = self.press.take() else {
            return Vec::new();
        };
        match press.state {
            State::Inert => Vec::new(),
            State::Child(slot) => vec![ViewRequest::Child {
                slot,
                event: ChildEvent::Cancel,
            }],
            State::Own(own) if own.dragging => match (own.drag, own.target) {
                (DragAction::MoveItem, Target::Item(item)) => vec![ViewRequest::CancelMove(item)],
                (DragAction::Marquee(mode), _) => vec![ViewRequest::Marquee {
                    rect: rect_between(own.from, own.last),
                    mode,
                    phase: Phase::Cancelled,
                }],
                _ => Vec::new(),
            },
            State::Own(_) => Vec::new(),
        }
    }
}

fn is_shown(view: &SceneView, item: ItemRef) -> bool {
    view.resolve(item).is_some_and(|id| view.item(id).is_some())
}

fn cancel_child(slot: SlotRef) -> Handled {
    Handled::one(ViewRequest::Child {
        slot,
        event: ChildEvent::Cancel,
    })
}

/// The same input, in the child's units.
fn to_child(slot: SlotRef, input: &Input, local: Vec2) -> Handled {
    let mut inner = *input;
    match &mut inner {
        Input::Down { at, .. }
        | Input::Move { at, .. }
        | Input::Up { at, .. }
        | Input::Wheel { at, .. } => *at = local,
        Input::Cancel { .. } | Input::Key { .. } => {},
    }
    Handled::one(ViewRequest::Child {
        slot,
        event: ChildEvent::Input(inner),
    })
}
