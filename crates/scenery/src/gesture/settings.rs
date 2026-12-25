use serde::{Deserialize, Serialize};

use super::{Button, Modifiers, SelectMode};
use crate::camera::GlideSettings;
use crate::hit::{HitKind, Within};
use crate::refs::Target;

/// Kinds of thing a press may begin on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    Item,
    /// A link from an item to itself.
    Loop,
    Link,
    Fold,
    Region,
    Ground,
}

impl TargetKind {
    pub(super) fn of(target: &Target, is_loop: bool) -> Self {
        match target {
            Target::Item(_) => Self::Item,
            Target::Link(_) if is_loop => Self::Loop,
            Target::Link(_) => Self::Link,
            Target::Fold(_) => Self::Fold,
            Target::Region(_) => Self::Region,
            Target::Ground(_) => Self::Ground,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DragAction {
    #[default]
    Nothing,
    Pan,
    Orbit,
    Marquee(SelectMode),
    /// Moves the item the press began on.
    MoveItem,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClickAction {
    #[default]
    Nothing,
    Select(SelectMode),
    Activate,
    Context,
}

/// What a button does. The first binding that fits a press is the one used.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub button: Button,
    /// Keys that must be held. Others may be.
    #[serde(default)]
    pub held: Modifiers,
    /// What the press has to begin on. Empty means anything.
    #[serde(default)]
    pub on: Vec<TargetKind>,
    #[serde(default)]
    pub drag: DragAction,
    #[serde(default)]
    pub click: ClickAction,
}

/// What a point may land on while certain keys are held. The first rule that fits is used.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HitRule {
    #[serde(default)]
    pub held: Modifiers,
    pub kinds: Vec<HitKind>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WheelUse {
    #[default]
    Zoom,
    Pan,
    /// Left to the page around the view.
    Page,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WheelRule {
    pub plain: WheelUse,
    /// Any of these held makes the wheel zoom, whatever `plain` says.
    pub zoom_with: [Modifiers; 2],
    /// Zoom factor for each `step_pixels` of scrolling.
    pub step: f32,
    pub step_pixels: f32,
}

impl Default for WheelRule {
    fn default() -> Self {
        Self {
            plain: WheelUse::Zoom,
            zoom_with: [
                Modifiers {
                    ctrl: true,
                    ..Modifiers::NONE
                },
                Modifiers {
                    meta: true,
                    ..Modifiers::NONE
                },
            ],
            step: 1.15,
            step_pixels: 40.0,
        }
    }
}

/// What one finger does on bare ground.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TouchGround {
    /// Scrolls the page around the view.
    #[default]
    Page,
    Pan,
}

/// Which point of a moved item stays under the pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveHold {
    /// Its middle.
    #[default]
    Middle,
    /// The point it was picked up by.
    Grab,
}

/// The ground point an orbit turns about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrbitPivot {
    /// The scene's own origin, wherever it is on screen.
    #[default]
    Origin,
    /// Whatever is in the middle of the view.
    Middle,
}

/// Which slots are offered input before the view itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChildRule {
    /// Any live slot under the pointer.
    #[default]
    Always,
    /// Only the slot that has the keyboard.
    Entered,
    Never,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GestureSettings {
    pub bindings: Vec<Binding>,
    pub hit: Vec<HitRule>,
    /// How far a pointer may stray, in screen units, and still click.
    pub click_slop: f32,
    /// Two clicks on one thing within this many milliseconds activate it.
    pub double_click: Option<u64>,
    pub wheel: WheelRule,
    /// Whether a wheel that pans glides to a stop.
    pub glide_wheel: bool,
    pub glide: GlideSettings,
    /// Turn and tilt for each screen unit of an orbit.
    pub orbit: (f32, f32),
    pub orbit_pivot: OrbitPivot,
    pub move_hold: MoveHold,
    /// What a host passes to `SceneView::items_within` for a marquee.
    pub marquee: Within,
    pub touch_ground: TouchGround,
    /// Whether one finger on an item moves it. Off, it does what it does on the ground.
    pub touch_moves_items: bool,
    /// Whether two fingers pan and zoom.
    pub pinch: bool,
    /// A finger held still this many milliseconds asks for the context menu when it lifts.
    pub touch_hold: Option<u64>,
    pub children: ChildRule,
    /// Whether stepping past the last stop comes round to the first. A view inside another
    /// turns this off, and the step goes on in the view around it.
    pub wrap: bool,
}

impl Default for GestureSettings {
    fn default() -> Self {
        let left = |held, on: &[TargetKind], drag, click| Binding {
            button: Button::Left,
            held,
            on: on.to_vec(),
            drag,
            click,
        };
        let replace = ClickAction::Select(SelectMode::Replace);
        let toggle = ClickAction::Select(SelectMode::Toggle);
        let none = Modifiers::NONE;
        Self {
            bindings: vec![
                left(Modifiers::ALT, &[], DragAction::Orbit, ClickAction::Nothing),
                left(
                    none,
                    &[TargetKind::Fold],
                    DragAction::Nothing,
                    ClickAction::Activate,
                ),
                left(none, &[TargetKind::Loop], DragAction::Nothing, replace),
                left(
                    Modifiers::SHIFT,
                    &[TargetKind::Item],
                    DragAction::MoveItem,
                    toggle,
                ),
                left(none, &[TargetKind::Item], DragAction::MoveItem, replace),
                left(Modifiers::SHIFT, &[], DragAction::Pan, ClickAction::Nothing),
                left(none, &[], DragAction::Pan, replace),
                Binding {
                    button: Button::Middle,
                    held: none,
                    on: Vec::new(),
                    drag: DragAction::Pan,
                    click: ClickAction::Nothing,
                },
                Binding {
                    button: Button::Right,
                    held: none,
                    on: Vec::new(),
                    drag: DragAction::Marquee(SelectMode::Replace),
                    click: ClickAction::Context,
                },
            ],
            hit: vec![
                HitRule {
                    held: Modifiers::SHIFT,
                    kinds: vec![HitKind::Fold, HitKind::Item, HitKind::Link],
                },
                HitRule {
                    held: none,
                    kinds: vec![HitKind::Fold, HitKind::Loop, HitKind::Item, HitKind::Link],
                },
            ],
            click_slop: 4.0,
            double_click: Some(400),
            wheel: WheelRule::default(),
            glide_wheel: true,
            glide: GlideSettings::default(),
            orbit: (0.005, 0.004),
            orbit_pivot: OrbitPivot::Origin,
            move_hold: MoveHold::Middle,
            marquee: Within::Middle,
            touch_ground: TouchGround::Page,
            touch_moves_items: true,
            pinch: true,
            touch_hold: None,
            children: ChildRule::Always,
            wrap: true,
        }
    }
}
