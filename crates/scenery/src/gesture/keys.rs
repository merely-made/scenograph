use super::{Gestures, Handled, Key, SelectMode, ViewRequest};
use crate::refs::Target;
use crate::slots::SlotRoutes;
use crate::view::SceneView;

impl Gestures {
    pub(super) fn key(&mut self, key: Key, view: &SceneView, slots: &dyn SlotRoutes) -> Handled {
        // A key reaches the view only when the child inside did not use it. Moving on leaves
        // the child, and the rest is not the view's to answer while a child has the keyboard.
        if self.entered.is_some() && matches!(key, Key::Activate | Key::Select) {
            return Handled::unused();
        }
        let left = self.entered.take();
        let mut requests: Vec<ViewRequest> =
            left.map(ViewRequest::LeaveChild).into_iter().collect();
        let focus = self.focus.filter(|target| match target {
            Target::Item(item) => view.resolve(*item).is_some(),
            other => view.semantics().iter().any(|stop| stop.target == *other),
        });
        match key {
            Key::Arrow(direction) => {
                let from = focus.and_then(|target| target.item());
                let Some(to) = view.item_toward(from, direction) else {
                    self.entered = left;
                    return Handled::unused();
                };
                self.go(Target::Item(to), &mut requests);
            },
            Key::Next | Key::Previous => {
                let back = key == Key::Previous;
                let ends = !self.settings.wrap && focus.is_some() && {
                    let stops = view.semantics();
                    let last = if back { stops.first() } else { stops.last() };
                    last.map(|stop| stop.target) == focus
                };
                match view.next_stop(focus, back).filter(|_| !ends) {
                    Some(to) => self.go(to, &mut requests),
                    None => {
                        self.focus = None;
                        return Handled {
                            requests,
                            used: false,
                        };
                    },
                }
            },
            Key::Activate => {
                let Some(target) = focus else {
                    return Handled::unused();
                };
                let slot = target.item().and_then(|item| slots.slot_of(view, item.id));
                match slot {
                    Some(slot) => {
                        self.entered = Some(slot);
                        requests.push(ViewRequest::EnterChild(slot));
                    },
                    None => requests.push(ViewRequest::Activate(target)),
                }
            },
            Key::Select => {
                let Some(target) = focus else {
                    return Handled::unused();
                };
                requests.push(ViewRequest::Select {
                    target,
                    mode: SelectMode::Toggle,
                });
            },
            Key::Escape => {
                requests.extend(self.end_press());
                if requests.is_empty() {
                    return Handled::unused();
                }
            },
        }
        Handled::with(requests)
    }

    fn go(&mut self, to: Target, requests: &mut Vec<ViewRequest>) {
        self.focus = Some(to);
        requests.push(ViewRequest::Focus(to));
    }
}
