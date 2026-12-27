//! One handler for pointers, touch, wheels and keys. It turns input into requests, and the
//! host decides which to carry out. Everything it does is set by [`GestureSettings`], whose
//! defaults are the map's own bindings.

use sceno::{Rect, Vec2};
use serde::{Deserialize, Serialize};

use crate::camera::{Camera, Glide};
use crate::hit::{Direction, HitKind};
use crate::refs::{FrameStamp, ItemRef, StaleFrame, Target};
use crate::slots::{SlotRef, SlotRoutes};
use crate::view::SceneView;

mod keys;
mod press;
mod settings;
mod touch;

pub use settings::{
    Binding, ChildRule, ClickAction, DragAction, GestureSettings, HitRule, MoveHold, OrbitPivot,
    TargetKind, TouchGround, WheelRule, WheelUse,
};

use press::Press;
use touch::Touches;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PointerId(pub u64);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PointerKind {
    #[default]
    Mouse,
    Pen,
    Touch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Button {
    Left,
    Middle,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

impl Modifiers {
    pub const NONE: Self = Self {
        shift: false,
        ctrl: false,
        alt: false,
        meta: false,
    };
    pub const SHIFT: Self = Self {
        shift: true,
        ..Self::NONE
    };
    pub const ALT: Self = Self {
        alt: true,
        ..Self::NONE
    };

    /// Whether every key in `wanted` is held.
    pub fn hold(self, wanted: Self) -> bool {
        (self.shift || !wanted.shift)
            && (self.ctrl || !wanted.ctrl)
            && (self.alt || !wanted.alt)
            && (self.meta || !wanted.meta)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Key {
    Arrow(Direction),
    /// The next stop in reading order, usually Tab.
    Next,
    Previous,
    Activate,
    Select,
    Escape,
}

/// Input in the view's own units, with its origin at the view's top left.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Input {
    Down {
        pointer: u64,
        kind: PointerKind,
        button: Button,
        at: Vec2,
        held: Modifiers,
        /// Milliseconds on any clock that does not go back.
        time: u64,
    },
    Move {
        pointer: u64,
        at: Vec2,
        held: Modifiers,
    },
    Up {
        pointer: u64,
        at: Vec2,
        held: Modifiers,
        time: u64,
    },
    /// The system took the pointer away.
    Cancel {
        pointer: u64,
    },
    /// A wheel or trackpad scroll in pixels. Positive y scrolls a page down.
    Wheel {
        at: Vec2,
        delta: Vec2,
        held: Modifiers,
    },
    Key {
        key: Key,
        held: Modifiers,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectMode {
    Replace,
    Toggle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    Going,
    Done,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChildEvent {
    /// Input in the content's own units.
    Input(Input),
    /// The pointer or the keyboard is no longer the child's.
    Cancel,
}

/// Something the input asks for. The host carries it out or drops it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ViewRequest {
    /// Select a target. Replacing with bare ground clears the selection.
    Select {
        target: Target,
        mode: SelectMode,
    },
    Activate(Target),
    Context {
        target: Target,
        at: Vec2,
    },
    /// The keyboard moved to this stop.
    Focus(Target),
    /// An item is being picked up. A host that will not allow it calls
    /// [`Gestures::refuse_move`], and the rest of the press does nothing.
    BeginMove(ItemRef),
    Move {
        item: ItemRef,
        /// Where its middle should go, in world units.
        to: Vec2,
    },
    EndMove(ItemRef),
    CancelMove(ItemRef),
    Marquee {
        rect: Rect,
        mode: SelectMode,
        phase: Phase,
    },
    Camera(Camera),
    /// The keyboard goes into an item's content.
    EnterChild(SlotRef),
    LeaveChild(SlotRef),
    /// For the content of a slot. If the child does not use it, the host passes the same
    /// input to [`Gestures::unhandled`].
    Child {
        slot: SlotRef,
        event: ChildEvent,
    },
}

/// What came of one input.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Handled {
    pub requests: Vec<ViewRequest>,
    /// Whether the view used it. When not, it belongs to whatever contains the view, such as
    /// a scrolling page.
    pub used: bool,
}

impl Handled {
    fn unused() -> Self {
        Self::default()
    }

    fn with(requests: Vec<ViewRequest>) -> Self {
        Self {
            requests,
            used: true,
        }
    }

    fn one(request: ViewRequest) -> Self {
        Self::with(vec![request])
    }
}

/// The input state of one mounted view.
#[derive(Clone, Debug)]
pub struct Gestures {
    settings: GestureSettings,
    press: Option<Press>,
    touches: Touches,
    glide: Glide,
    /// The last click, to tell a second one.
    clicked: Option<(Target, u64)>,
    focus: Option<Target>,
    entered: Option<SlotRef>,
    /// Screen units for each unit of the view.
    scale: f32,
    /// The zoom that fits everything, which may lie below the usual limit.
    fitted_zoom: Option<f32>,
}

impl Gestures {
    pub fn new(settings: GestureSettings) -> Self {
        Self {
            settings,
            press: None,
            touches: Touches::default(),
            glide: Glide::default(),
            clicked: None,
            focus: None,
            entered: None,
            scale: 1.0,
            fitted_zoom: None,
        }
    }

    pub fn settings(&self) -> &GestureSettings {
        &self.settings
    }

    /// Changes the bindings. A press under way keeps the ones it began with.
    pub fn set_settings(&mut self, settings: GestureSettings) {
        self.settings = settings;
    }

    /// How large a unit of this view is on screen, for a view inside another. Distances such
    /// as the click slop are kept in screen units.
    pub fn set_scale(&mut self, scale: f32) {
        if scale.is_finite() && scale > 0.0 {
            self.scale = scale;
        }
    }

    pub fn set_fitted_zoom(&mut self, zoom: Option<f32>) {
        self.fitted_zoom = zoom;
    }

    /// Where the keyboard is.
    pub fn focus(&self) -> Option<Target> {
        self.focus
    }

    pub fn set_focus(&mut self, focus: Option<Target>) {
        self.focus = focus;
    }

    /// The slot that has the keyboard.
    pub fn entered(&self) -> Option<SlotRef> {
        self.entered
    }

    /// Whether a press is under way, so that the host should keep sending its pointer here.
    pub fn is_pressed(&self) -> bool {
        self.press.is_some() || self.touches.is_pinching()
    }

    /// Whether the view is still gliding and wants another frame.
    pub fn is_gliding(&self) -> bool {
        self.press.is_none() && self.glide.is_moving()
    }

    /// Motion retained in a host's saved camera, in view units per frame.
    pub fn glide_velocity(&self) -> Vec2 {
        self.glide.velocity
    }

    pub fn restore_glide(&mut self, velocity: Vec2) {
        self.glide.velocity = velocity;
    }

    pub fn stop_glide(&mut self) {
        self.glide = Glide::default();
    }

    /// The host did not allow the last [`ViewRequest::BeginMove`].
    pub fn refuse_move(&mut self) {
        if let Some(press) = &mut self.press {
            press.refuse();
        }
    }

    /// Takes one input. `stamp` is the frame it was aimed at.
    ///
    /// # Errors
    ///
    /// [`StaleFrame`] when a press or a wheel turn was aimed at an earlier frame. Nothing is
    /// asked for. Moves and releases go with the press they belong to and are never stale.
    pub fn handle(
        &mut self,
        stamp: FrameStamp,
        input: &Input,
        view: &SceneView,
        slots: &dyn SlotRoutes,
    ) -> Result<Handled, StaleFrame> {
        let aimed = matches!(input, Input::Down { .. } | Input::Wheel { .. });
        if aimed && stamp != view.stamp() {
            return Err(StaleFrame {
                given: stamp,
                current: view.stamp(),
            });
        }
        if let Some(to_child) = self.child_input(input, view, slots) {
            return Ok(to_child);
        }
        Ok(self.own_input(input, view, slots))
    }

    /// Takes back an input that a child did not use.
    pub fn unhandled(
        &mut self,
        input: &Input,
        view: &SceneView,
        slots: &dyn SlotRoutes,
    ) -> Handled {
        if matches!(input, Input::Down { .. }) {
            self.press = None;
        }
        self.own_input(input, view, slots)
    }

    /// Moves a glide on by one frame.
    pub fn step(&mut self, view: &SceneView) -> Option<ViewRequest> {
        if !self.is_gliding() {
            return None;
        }
        let mut camera = view.camera();
        self.glide.step(&mut camera, &self.settings.glide);
        Some(ViewRequest::Camera(camera))
    }

    /// Ends whatever is under way, as when the window loses the keyboard.
    pub fn cancel(&mut self) -> Vec<ViewRequest> {
        self.glide = Glide::default();
        self.touches = Touches::default();
        let mut requests = self.end_press();
        if let Some(slot) = self.entered.take() {
            requests.push(ViewRequest::LeaveChild(slot));
        }
        requests
    }

    fn own_input(&mut self, input: &Input, view: &SceneView, slots: &dyn SlotRoutes) -> Handled {
        match *input {
            Input::Down { kind, .. } => {
                if kind == PointerKind::Touch {
                    self.touch_down(input, view)
                } else {
                    self.press_down(input, view)
                }
            },
            Input::Move { pointer, at, held } => {
                if let Some(pinched) = self.touch_move(pointer, at, view) {
                    return pinched;
                }
                self.press_move(pointer, at, held, view)
            },
            Input::Up {
                pointer,
                at,
                held,
                time,
            } => {
                if let Some(touched) = self.touch_up(pointer, at, time, view) {
                    return touched;
                }
                self.press_up(pointer, at, held, time, view)
            },
            Input::Cancel { pointer } => {
                let pinched = self.touches.lift(pointer);
                let ours = self.press.as_ref().is_some_and(|p| p.pointer == pointer);
                self.glide = Glide::default();
                if ours {
                    Handled::with(self.end_press())
                } else {
                    Handled {
                        used: pinched,
                        ..Handled::unused()
                    }
                }
            },
            Input::Wheel { at, delta, held } => self.wheel(at, delta, held, view),
            Input::Key { key, .. } => self.key(key, view, slots),
        }
    }

    /// The limits a zoom is held to.
    fn hold_zoom(&self, zoom: f32, view: &SceneView) -> f32 {
        view.settings().limits.hold_zoom(zoom, self.fitted_zoom)
    }

    fn wheel(&mut self, at: Vec2, delta: Vec2, held: Modifiers, view: &SceneView) -> Handled {
        let rule = self.settings.wheel;
        let zooms = rule.zoom_with.iter().any(|keys| held.hold(*keys));
        let mut camera = view.camera();
        match if zooms { WheelUse::Zoom } else { rule.plain } {
            WheelUse::Page => return Handled::unused(),
            WheelUse::Zoom => {
                let factor = libm::powf(rule.step, -delta.y / rule.step_pixels);
                // A very long scroll is still a scroll, not a zoom of nothing.
                let zoom = (camera.zoom * factor).clamp(f32::MIN_POSITIVE, f32::MAX);
                camera.zoom_about(at, self.hold_zoom(zoom, view));
            },
            WheelUse::Pan if self.settings.glide_wheel => {
                self.glide.velocity.x -= delta.x;
                self.glide.velocity.y -= delta.y;
                return Handled::with(Vec::new());
            },
            WheelUse::Pan => camera.pan(Vec2::new(-delta.x, -delta.y)),
        }
        self.glide = Glide::default();
        Handled::one(ViewRequest::Camera(camera))
    }

    fn kinds(&self, held: Modifiers) -> &[HitKind] {
        let rule = self.settings.hit.iter().find(|rule| held.hold(rule.held));
        rule.map_or(&HitKind::USUAL, |rule| &rule.kinds)
    }
}

#[cfg(test)]
mod tests;
