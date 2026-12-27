//! Which items get a label and where it goes.

use std::borrow::Cow;

use sceno::{InstanceId, Rect, Size2, Vec2};
use serde::{Deserialize, Serialize};

use crate::geometry::{centre_of, far_corner, rects_meet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LabelSide {
    Above,
    #[default]
    Below,
    Left,
    Right,
}

impl LabelSide {
    pub const ALL: [Self; 4] = [Self::Above, Self::Below, Self::Left, Self::Right];
}

/// The sides to try, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sides {
    list: [LabelSide; 4],
    count: usize,
}

impl Sides {
    /// This side or none.
    pub fn only(side: LabelSide) -> Self {
        Self {
            list: [side; 4],
            count: 1,
        }
    }

    /// This side, then the others.
    pub fn starting(side: LabelSide) -> Self {
        let mut list = [side; 4];
        let rest = LabelSide::ALL.into_iter().filter(|other| *other != side);
        for (slot, other) in list[1..].iter_mut().zip(rest) {
            *slot = other;
        }
        Self { list, count: 4 }
    }

    pub fn iter(&self) -> impl Iterator<Item = LabelSide> + '_ {
        self.list[..self.count].iter().copied()
    }
}

/// An item that would like a label. Ask in order of importance: an earlier wish keeps its
/// place over a later one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LabelWish {
    pub instance: InstanceId,
    /// Screen bounds of what is being labelled.
    pub body: Rect,
    /// Measured size of the text on screen.
    pub text: Size2,
    /// Space between the body and the text.
    pub gap: f32,
    pub sides: Sides,
    /// Accept less width than the text needs. The host then shortens the text.
    pub squeeze: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LabelSettings {
    /// The most labels to place.
    pub budget: usize,
    /// How many wishes to consider for each label in the budget. This bounds the work on a
    /// crowded view.
    pub look_past: usize,
    /// Clear space kept around each label.
    pub spacing: f32,
    /// Keep labels inside the view.
    pub inside: bool,
    /// Give a label up when every side is taken. Off, it lands on its first side regardless.
    pub drop_crowded: bool,
}

impl Default for LabelSettings {
    fn default() -> Self {
        Self {
            budget: 40,
            look_past: 64,
            spacing: 0.0,
            inside: false,
            drop_crowded: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedLabel {
    pub instance: InstanceId,
    pub side: LabelSide,
    pub rect: Rect,
    /// The room is narrower than the text, so the host has to shorten it.
    pub shortened: bool,
}

/// Places labels one wish at a time, clear of `obstacles` and of each other. The wishes are
/// read only as far as needed, so a host can measure each text as it is asked for.
pub fn place_labels(
    wishes: impl IntoIterator<Item = LabelWish>,
    obstacles: &[Rect],
    view: Size2,
    settings: &LabelSettings,
) -> Vec<PlacedLabel> {
    let mut placed: Vec<PlacedLabel> = Vec::new();
    if settings.budget == 0 {
        return placed;
    }
    let most = settings.budget.saturating_mul(settings.look_past.max(1));
    for wish in wishes.into_iter().take(most) {
        let options = wish.sides.iter().filter_map(|side| {
            let rect = label_rect(&wish, side, view, settings.inside);
            let shortened = rect.size.w + 0.01 < wish.text.w;
            let roomy = rect.size.w > 0.0 && rect.size.h > 0.0 && (wish.squeeze || !shortened);
            roomy.then_some(PlacedLabel {
                instance: wish.instance,
                side,
                rect,
                shortened,
            })
        });
        let mut first = None;
        let mut chosen = None;
        for option in options {
            let taken = placed
                .iter()
                .map(|held| held.rect)
                .chain(obstacles.iter().copied())
                .any(|other| rects_meet(option.rect, other, settings.spacing));
            if !taken {
                chosen = Some(option);
                break;
            }
            first = first.or(Some(option));
        }
        if !settings.drop_crowded {
            chosen = chosen.or(first);
        }
        if let Some(label) = chosen {
            placed.push(label);
            if placed.len() >= settings.budget {
                break;
            }
        }
    }
    placed
}

/// Position a single label when the host supplies the candidate order and obstacles.
pub fn label_rect(wish: &LabelWish, side: LabelSide, view: Size2, inside: bool) -> Rect {
    let centre = centre_of(wish.body);
    let far = far_corner(wish.body);
    let Size2 { w, h } = wish.text;
    let middle = Vec2::new(centre.x - w * 0.5, centre.y - h * 0.5);
    let origin = match side {
        LabelSide::Above => Vec2::new(middle.x, wish.body.origin.y - wish.gap - h),
        LabelSide::Below => Vec2::new(middle.x, far.y + wish.gap),
        LabelSide::Left => Vec2::new(wish.body.origin.x - wish.gap - w, middle.y),
        LabelSide::Right => Vec2::new(far.x + wish.gap, middle.y),
    };
    if !inside {
        return Rect::new(origin, wish.text);
    }
    let (w, h) = (w.min(view.w).max(0.0), h.min(view.h).max(0.0));
    let held = |at: f32, length: f32, room: f32| at.clamp(0.0, (room - length).max(0.0));
    match side {
        LabelSide::Above | LabelSide::Below => Rect::new(
            Vec2::new(
                held(centre.x - w * 0.5, w, view.w),
                held(origin.y, h, view.h),
            ),
            Size2::new(w, h),
        ),
        LabelSide::Left => {
            let edge = wish.body.origin.x - wish.gap;
            let width = edge.clamp(0.0, w);
            Rect::new(
                Vec2::new((edge - width).max(0.0), held(middle.y, h, view.h)),
                Size2::new(width, h),
            )
        },
        LabelSide::Right => {
            let left = origin.x.min(view.w);
            Rect::new(
                Vec2::new(left, held(middle.y, h, view.h)),
                Size2::new((view.w - left).clamp(0.0, w), h),
            )
        },
    }
}

/// Shortens a text to `max` characters by cutting its end.
pub fn cut_end(text: &str, max: usize) -> Cow<'_, str> {
    if text.chars().nth(max).is_none() {
        return Cow::Borrowed(text);
    }
    let mut cut: String = text.chars().take(max.saturating_sub(1)).collect();
    cut.push('…');
    Cow::Owned(cut)
}

/// Shortens a text to about `max` characters by cutting its middle at word edges, which keeps
/// apart two long names that begin alike.
pub fn cut_middle(text: &str, max: usize) -> Cow<'_, str> {
    const MARK: &str = " … ";
    const MARK_CHARS: usize = 3;
    /// How far a cut may move to land on a word edge.
    const SNAP: usize = 6;
    let chars: Vec<char> = text.chars().collect();
    let count = chars.len();
    if count <= max || max <= MARK_CHARS + 1 {
        return Cow::Borrowed(text);
    }
    let keep = max - MARK_CHARS;
    let word_starts = |at: usize| at == 0 || chars[at - 1].is_whitespace();
    let mut tail = count - keep / 2;
    if !word_starts(tail) {
        let ahead = (0..SNAP)
            .take_while(|step| tail + step < count)
            .find(|step| chars[tail + step].is_whitespace());
        let back = (1..=SNAP)
            .take_while(|step| *step < tail)
            .find(|step| chars[tail - step].is_whitespace());
        match (ahead, back) {
            (Some(ahead), _) => tail += ahead + 1,
            (None, Some(back)) => tail -= back - 1,
            (None, None) => {},
        }
    }
    let mut head = keep.saturating_sub(count - tail).clamp(1, tail);
    if !word_starts(head)
        && let Some(back) = (1..=SNAP)
            .take_while(|step| *step < head)
            .find(|step| chars[head - step].is_whitespace())
    {
        head -= back;
    }
    let start: String = chars[..head].iter().collect();
    let end: String = chars[tail..].iter().collect();
    Cow::Owned(format!("{}{MARK}{}", start.trim_end(), end.trim_start()))
}

#[cfg(test)]
#[path = "labels_tests.rs"]
mod tests;
