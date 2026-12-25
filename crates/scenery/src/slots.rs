//! Content a host puts inside items: documents, live panes, other scenes. The host decides
//! what fills each slot. This module makes the refusals stick and bounds the nesting.

use std::collections::HashMap;

use sceno::{InstanceId, Size2, Vec2};
use scenotime::SceneEpoch;
use serde::{Deserialize, Serialize};

use crate::geometry::{Affine2, Outline};
use crate::refs::{ItemRef, ViewId};
use crate::view::SceneView;

mod marks;

pub use marks::MeasuredMarks;

/// Counts the bindings an item's slot has had. Anything sent for an earlier one is dropped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BindingGeneration(pub u64);

/// One binding of one item's slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SlotRef {
    pub item: ItemRef,
    pub generation: BindingGeneration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SlotSettings {
    /// The most slots that may enclose one another.
    pub max_depth: u8,
}

impl Default for SlotSettings {
    fn default() -> Self {
        Self { max_depth: 4 }
    }
}

/// Who decides the size of a slot's content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlotSizing {
    /// The scene. Content that comes out larger is clipped.
    #[default]
    Assigned,
    /// The content, within the width it is offered. The item takes the size it reports.
    Measured,
}

/// An item that wants content.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotWish {
    pub instance: InstanceId,
    pub sizing: SlotSizing,
    /// Space kept inside the body, in the item's units.
    pub inset: f32,
    /// The room to offer measured content. `None` offers the body as it is, which has
    /// already taken the size of the last measurement.
    pub offer: Option<Size2>,
}

impl SlotWish {
    pub fn new(instance: InstanceId) -> Self {
        Self {
            instance,
            sizing: SlotSizing::Assigned,
            inset: 0.0,
            offer: None,
        }
    }
}

/// What the host is asked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotAsk {
    pub slot: SlotRef,
    /// Room for the content, in its own layout units. Zooming does not change it.
    pub allocation: Size2,
    pub sizing: SlotSizing,
    /// Screen units per layout unit, for content that is drawn as pixels.
    pub scale: f32,
    /// How many slots enclose this one. A scene mounted here starts its own at one more.
    pub depth: u8,
}

/// Why a slot shows nothing of its content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    Denied,
    /// It was allowed before and no longer is.
    Withdrawn,
    /// Too many slots enclose it. The host is not asked.
    TooDeep,
    Failed,
}

/// The host's answer. `C` is whatever the host paints with.
#[derive(Clone, Debug, PartialEq)]
pub enum SlotAnswer<C> {
    Content {
        content: C,
        /// The size the content came out at.
        measured: Option<Size2>,
    },
    /// Allowed, and not ready. What the slot last showed stays.
    Pending,
    Refused(Refusal),
}

pub trait SlotHost<C> {
    /// Fills a slot. Called once a frame for each slot in view.
    fn fill(&mut self, ask: &SlotAsk) -> SlotAnswer<C>;
}

impl<C, F: FnMut(&SlotAsk) -> SlotAnswer<C>> SlotHost<C> for F {
    fn fill(&mut self, ask: &SlotAsk) -> SlotAnswer<C> {
        self(ask)
    }
}

/// A slot as it is shown in a frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub slot: SlotRef,
    pub depth: u8,
    pub allocation: Size2,
    /// From the content's own units, with its origin at the top left, to the screen.
    pub to_view: Affine2,
    /// The room it has, in the item's units.
    pub clip: Outline,
    /// The content's origin, in the item's units.
    pub origin: Vec2,
}

impl Slot {
    /// A screen point in the content's units, when it lies in the slot.
    pub fn local(&self, at: Vec2) -> Option<Vec2> {
        let local = self.to_view.inverse()?.apply(at);
        self.clip
            .contains(Vec2::new(local.x + self.origin.x, local.y + self.origin.y))
            .then_some(local)
    }

    /// A screen point in the content's units, inside the slot or not. A drag that began
    /// inside goes on outside.
    pub fn local_unclipped(&self, at: Vec2) -> Option<Vec2> {
        Some(self.to_view.inverse()?.apply(at))
    }
}

#[derive(Clone, Debug)]
struct Held<C> {
    generation: BindingGeneration,
    allocation: Size2,
    origin: Vec2,
    sizing: SlotSizing,
    inset: f32,
    state: State<C>,
    measured: Option<Size2>,
    asked: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum State<C> {
    Waiting,
    Live(C),
    Refused(Refusal),
}

/// The slots of one mounted view.
#[derive(Clone, Debug)]
pub struct Slots<C> {
    settings: SlotSettings,
    depth: u8,
    view: Option<(ViewId, SceneEpoch)>,
    held: HashMap<InstanceId, Held<C>>,
    next: u64,
}

/// What one round of asking changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SlotChanges {
    /// Items whose measured size changed. The view has to build them again.
    pub resized: Vec<InstanceId>,
    /// Slots that just lost their content. Anything they held, such as pointer capture or
    /// keyboard focus, is over.
    pub ended: Vec<SlotRef>,
}

impl<C> Slots<C> {
    /// `depth` is how many slots enclose the view: zero for a view that is not in one.
    pub fn new(depth: u8, settings: SlotSettings) -> Self {
        Self {
            settings,
            depth,
            view: None,
            held: HashMap::new(),
            next: 1,
        }
    }

    pub fn depth(&self) -> u8 {
        self.depth
    }

    /// Asks the host about every wished-for slot in view. Slots off screen keep their state,
    /// and items no longer wishing for one lose theirs.
    pub fn refresh(
        &mut self,
        view: &SceneView,
        wishes: &[SlotWish],
        host: &mut dyn SlotHost<C>,
    ) -> SlotChanges {
        let mut changes = SlotChanges::default();
        let stamp = view.stamp();
        let mount = (stamp.view, stamp.epoch);
        if self.view.is_some_and(|held| held != mount) {
            self.close_all(&mut changes);
        }
        self.view = Some(mount);
        for held in self.held.values_mut() {
            held.asked = false;
        }
        let in_view: std::collections::HashSet<InstanceId> =
            view.items_in_view().map(|item| item.instance).collect();
        for wish in wishes {
            let Some(item) = view.item(wish.instance) else {
                continue;
            };
            let Some(bounds) = item.body.bounds() else {
                continue;
            };
            let room = |length: f32| (length - wish.inset * 2.0).max(0.0);
            let allocation = Size2::new(room(bounds.size.w), room(bounds.size.h));
            let origin = Vec2::new(bounds.origin.x + wish.inset, bounds.origin.y + wish.inset);
            let next = &mut self.next;
            let held = self.held.entry(wish.instance).or_insert_with(|| Held {
                generation: take(next),
                allocation,
                origin,
                sizing: wish.sizing,
                inset: wish.inset,
                state: State::Waiting,
                measured: None,
                asked: true,
            });
            held.asked = true;
            held.allocation = allocation;
            held.origin = origin;
            held.sizing = wish.sizing;
            held.inset = wish.inset;
            if !in_view.contains(&wish.instance) {
                continue;
            }
            let slot = SlotRef {
                item: view.item_ref(wish.instance),
                generation: held.generation,
            };
            let answer = if self.depth >= self.settings.max_depth {
                SlotAnswer::Refused(Refusal::TooDeep)
            } else {
                host.fill(&SlotAsk {
                    slot,
                    allocation: wish
                        .offer
                        .filter(|_| wish.sizing == SlotSizing::Measured)
                        .unwrap_or(allocation),
                    sizing: wish.sizing,
                    scale: item.to_screen.stretch(),
                    depth: self.depth,
                })
            };
            settle(held, slot, answer, next, &mut changes);
        }
        self.drop_unwished(view, &mut changes);
        changes
    }

    fn drop_unwished(&mut self, view: &SceneView, changes: &mut SlotChanges) {
        self.held.retain(|&instance, held| {
            if !held.asked && matches!(held.state, State::Live(_)) {
                changes.ended.push(SlotRef {
                    item: view.item_ref(instance),
                    generation: held.generation,
                });
            }
            held.asked
        });
        changes.ended.sort_unstable_by_key(|slot| slot.item);
    }

    fn close_all(&mut self, changes: &mut SlotChanges) {
        let Some((view, epoch)) = self.view else {
            return;
        };
        for (id, held) in self.held.drain() {
            if matches!(held.state, State::Live(_)) {
                changes.ended.push(SlotRef {
                    item: ItemRef { view, epoch, id },
                    generation: held.generation,
                });
            }
        }
    }

    fn live(&self, slot: SlotRef) -> Option<&Held<C>> {
        let (view, epoch) = self.view?;
        let held = self.held.get(&slot.item.id)?;
        let same = slot.item.view == view
            && slot.item.epoch == epoch
            && held.generation == slot.generation
            && matches!(held.state, State::Live(_));
        same.then_some(held)
    }

    /// Whether this binding still shows content and may be sent input.
    pub fn accepts(&self, slot: SlotRef) -> bool {
        self.live(slot).is_some()
    }

    /// Whether these slots were last filled for this mount and epoch. After an epoch change
    /// nothing is shown until the host has been asked again.
    fn fits(&self, view: ViewId, epoch: SceneEpoch) -> bool {
        self.view == Some((view, epoch))
    }

    /// The content of an item's slot, while the host allows it.
    pub fn content(&self, view: &SceneView, instance: InstanceId) -> Option<&C> {
        if !self.fits(view.id(), view.stamp().epoch) {
            return None;
        }
        match &self.held.get(&instance)?.state {
            State::Live(content) => Some(content),
            State::Waiting | State::Refused(_) => None,
        }
    }

    pub fn refusal(&self, instance: InstanceId) -> Option<Refusal> {
        match self.held.get(&instance)?.state {
            State::Refused(refusal) => Some(refusal),
            _ => None,
        }
    }

    /// The size an item's content reported, inset included.
    pub fn measured(&self, view: ViewId, epoch: SceneEpoch, instance: InstanceId) -> Option<Size2> {
        if !self.fits(view, epoch) {
            return None;
        }
        let held = self.held.get(&instance)?;
        let size = held.measured?;
        (held.sizing == SlotSizing::Measured)
            .then(|| Size2::new(size.w + held.inset * 2.0, size.h + held.inset * 2.0))
    }

    /// Takes a size that arrived outside a frame. `false` when it belongs to an earlier
    /// binding, and nothing changes.
    pub fn take_measure(&mut self, slot: SlotRef, size: Size2) -> bool {
        let known = self.fits(slot.item.view, slot.item.epoch);
        match self.held.get_mut(&slot.item.id) {
            Some(held) if known && held.generation == slot.generation && is_size(size) => {
                held.measured = Some(size);
                true
            },
            _ => false,
        }
    }

    /// The slot an item shows in this frame. `None` when it shows none.
    pub fn slot(&self, view: &SceneView, instance: InstanceId) -> Option<Slot> {
        self.content(view, instance)?;
        let held = self.held.get(&instance)?;
        let item = view.item(instance)?;
        Some(Slot {
            slot: SlotRef {
                item: view.item_ref(instance),
                generation: held.generation,
            },
            depth: self.depth,
            allocation: held.allocation,
            to_view: item.to_screen.then(&Affine2::placed(1.0, held.origin)),
            clip: item.body.grown(-held.inset),
            origin: held.origin,
        })
    }

    /// The slot under a screen point and the point in its content's units. Only the topmost
    /// item is considered, so a covered slot gets nothing.
    pub fn slot_at(&self, view: &SceneView, at: Vec2) -> Option<(Slot, Vec2)> {
        let slot = self.slot(view, view.item_at(at)?)?;
        let local = slot.local(at)?;
        Some((slot, local))
    }

    /// Live slots back to front.
    pub fn shown(&self, view: &SceneView) -> Vec<Slot> {
        view.items_in_view()
            .filter_map(|item| self.slot(view, item.instance))
            .collect()
    }
}

/// Where input for a slot goes now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Route {
    /// To the content, at this point in its units.
    Live(Vec2),
    /// Nowhere. The host withdrew the content, which hears nothing more.
    Refused,
    /// Nowhere. The item went away or was bound again.
    Gone,
}

/// The part of [`Slots`] that input needs, whatever the content is.
pub trait SlotRoutes {
    /// The live slot under a screen point, and the point in its content's units.
    fn slot_at(&self, view: &SceneView, at: Vec2) -> Option<(SlotRef, Vec2)>;

    /// The live slot of an item.
    fn slot_of(&self, view: &SceneView, instance: InstanceId) -> Option<SlotRef>;

    /// Where a point goes for a slot that already has the pointer, inside it or not.
    fn route(&self, view: &SceneView, slot: SlotRef, at: Vec2) -> Route;
}

impl<C> SlotRoutes for Slots<C> {
    fn slot_at(&self, view: &SceneView, at: Vec2) -> Option<(SlotRef, Vec2)> {
        let (slot, local) = Self::slot_at(self, view, at)?;
        Some((slot.slot, local))
    }

    fn slot_of(&self, view: &SceneView, instance: InstanceId) -> Option<SlotRef> {
        Some(self.slot(view, instance)?.slot)
    }

    fn route(&self, view: &SceneView, slot: SlotRef, at: Vec2) -> Route {
        if self.accepts(slot)
            && let Some(local) = self
                .slot(view, slot.item.id)
                .and_then(|shown| shown.local_unclipped(at))
        {
            return Route::Live(local);
        }
        let same = self.fits(slot.item.view, slot.item.epoch);
        if same && self.refusal(slot.item.id).is_some() {
            Route::Refused
        } else {
            Route::Gone
        }
    }
}

/// A view without slots.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoSlots;

impl SlotRoutes for NoSlots {
    fn slot_at(&self, _view: &SceneView, _at: Vec2) -> Option<(SlotRef, Vec2)> {
        None
    }

    fn slot_of(&self, _view: &SceneView, _instance: InstanceId) -> Option<SlotRef> {
        None
    }

    fn route(&self, _view: &SceneView, _slot: SlotRef, _at: Vec2) -> Route {
        Route::Gone
    }
}

fn take(next: &mut u64) -> BindingGeneration {
    let generation = BindingGeneration(*next);
    *next += 1;
    generation
}

fn is_size(size: Size2) -> bool {
    size.w.is_finite() && size.h.is_finite() && size.w >= 0.0 && size.h >= 0.0
}

fn settle<C>(
    held: &mut Held<C>,
    slot: SlotRef,
    answer: SlotAnswer<C>,
    next: &mut u64,
    changes: &mut SlotChanges,
) {
    match answer {
        SlotAnswer::Content { content, measured } => {
            held.state = State::Live(content);
            let measured = measured.filter(|size| is_size(*size));
            if held.sizing == SlotSizing::Measured
                && measured.is_some()
                && measured != Some(held.allocation)
                && measured != held.measured
            {
                changes.resized.push(slot.item.id);
            }
            held.measured = measured.or(held.measured);
        },
        SlotAnswer::Pending => {
            if matches!(held.state, State::Refused(_)) {
                held.state = State::Waiting;
            }
        },
        SlotAnswer::Refused(refusal) => {
            if matches!(held.state, State::Live(_)) {
                changes.ended.push(slot);
            }
            if !matches!(held.state, State::Refused(_)) {
                held.generation = take(next);
                if held.measured.take().is_some() && held.sizing == SlotSizing::Measured {
                    changes.resized.push(slot.item.id);
                }
            }
            held.state = State::Refused(refusal);
        },
    }
}

#[cfg(test)]
mod tests;
