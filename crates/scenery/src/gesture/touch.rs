use sceno::Vec2;

use super::{Button, ClickAction, Gestures, Handled, Input, TouchGround, ViewRequest};
use crate::camera::Glide;
use crate::geometry::length_of;
use crate::refs::Target;
use crate::view::SceneView;

/// Fingers on the view, in the order they landed.
#[derive(Clone, Debug, Default)]
pub(super) struct Touches {
    down: Vec<(u64, Vec2)>,
    /// Two fingers have taken over. It lasts until every finger has lifted, so that the last
    /// one up does not drag anything.
    pinching: bool,
}

impl Touches {
    pub(super) fn is_pinching(&self) -> bool {
        self.pinching
    }

    /// Takes a finger away. Returns whether it was part of a pinch.
    pub(super) fn lift(&mut self, pointer: u64) -> bool {
        let known = self.down.iter().any(|(id, _)| *id == pointer);
        self.down.retain(|(id, _)| *id != pointer);
        let pinched = known && self.pinching;
        if self.down.is_empty() {
            self.pinching = false;
        }
        pinched
    }
}

impl Gestures {
    pub(super) fn touch_down(&mut self, input: &Input, view: &SceneView) -> Handled {
        let Input::Down {
            pointer,
            at,
            held,
            time,
            ..
        } = *input
        else {
            return Handled::unused();
        };
        self.glide = Glide::default();
        self.touches.down.push((pointer, at));
        if self.touches.down.len() >= 2 && self.settings.pinch {
            self.touches.pinching = true;
            return Handled::with(self.end_press());
        }
        let target = view.target_at(at, self.kinds(held));
        let on_item = target.item().is_some() && self.settings.touch_moves_items;
        let handled = self.begin(pointer, Button::Left, at, held, time, target, view);
        if !on_item && self.settings.touch_ground == TouchGround::Page {
            // The page may scroll with it. A tap still counts.
            return Handled::unused();
        }
        handled
    }

    /// Moves a pinch on. `None` when the finger is not part of one.
    pub(super) fn touch_move(
        &mut self,
        pointer: u64,
        at: Vec2,
        view: &SceneView,
    ) -> Option<Handled> {
        let index = self
            .touches
            .down
            .iter()
            .position(|(id, _)| *id == pointer)?;
        let before = self.touches.down.clone();
        self.touches.down[index].1 = at;
        if !self.touches.pinching {
            let paged = self.settings.touch_ground == TouchGround::Page;
            let on_item = self
                .held_still(pointer, 0)
                .is_none_or(|(_, target)| target.item().is_some());
            let strayed = length_of(at.x - before[index].1.x, at.y - before[index].1.y)
                > self.settings.click_slop / self.scale;
            if paged && (!on_item || !self.settings.touch_moves_items) {
                if strayed {
                    self.press = None;
                } else {
                    self.touches.down[index].1 = before[index].1;
                }
                return Some(Handled::unused());
            }
            return None;
        }
        let (Some(from), Some(to)) = (pair(&before), pair(&self.touches.down)) else {
            return Some(Handled::with(Vec::new()));
        };
        let mut camera = view.camera();
        let held = camera.to_world(from.0);
        let scale = if from.1 > 1.0 && to.1 > 1.0 {
            to.1 / from.1
        } else {
            1.0
        };
        camera.zoom = self.hold_zoom(camera.zoom * scale, view);
        camera.hold_at(held, to.0);
        Some(Handled::one(ViewRequest::Camera(camera)))
    }

    /// What a finger that lifts without moving asks for, when it was held long enough.
    pub(super) fn long_hold(&self, pointer: u64, time: u64) -> Option<Target> {
        let least = self.settings.touch_hold?;
        self.touches.down.iter().find(|(id, _)| *id == pointer)?;
        let (held, target) = self.held_still(pointer, time)?;
        (held >= least).then_some(target)
    }

    pub(super) fn touch_up(
        &mut self,
        pointer: u64,
        at: Vec2,
        time: u64,
        view: &SceneView,
    ) -> Option<Handled> {
        let long = self.long_hold(pointer, time);
        if self.touches.lift(pointer) {
            return Some(Handled::with(Vec::new()));
        }
        let target = long?;
        self.press = None;
        Some(Handled::with(self.click(
            target,
            ClickAction::Context,
            at,
            time,
            view,
        )))
    }
}

/// The middle of the first two fingers and the distance between them.
fn pair(down: &[(u64, Vec2)]) -> Option<(Vec2, f32)> {
    let [(_, a), (_, b), ..] = down else {
        return None;
    };
    Some((
        Vec2::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5),
        length_of(a.x - b.x, a.y - b.y),
    ))
}
