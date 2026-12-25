use std::sync::Arc;

use paint_list_api::PaintCmd;
use sceno::{Rect, Vec2};

use super::canvas::{clip_to, joined, push_transform};
use super::{
    Canvas, ClipShape, HostedSlot, Layer, PresentedFrame, Resources, SlotContent, overlaps,
    paint_texture,
};
use crate::refs::FrameStamp;
use crate::slots::Slot;

#[derive(Default)]
struct Run {
    commands: Vec<PaintCmd>,
    resources: Option<Arc<Resources>>,
}

/// Everything painted between two rounds of hosted content, then that round.
#[derive(Default)]
struct Level {
    runs: Vec<Run>,
    hosted: Vec<HostedSlot>,
}

/// Sorts units into as few layers as keep the stacking right. A unit rises a level only
/// when it overlaps hosted content beneath it, or a unit that had to rise.
pub(super) struct Levels {
    levels: Vec<Level>,
    /// What later units must be painted above, and from which level.
    raised: Vec<(Rect, usize)>,
    own: Option<Arc<Resources>>,
}

impl Levels {
    pub(super) fn new(own: Option<Arc<Resources>>) -> Self {
        Self {
            levels: vec![Level::default()],
            raised: Vec::new(),
            own,
        }
    }

    /// The ground and the links, under every item.
    pub(super) fn beneath(&mut self, out: &mut Canvas) {
        self.take(out, 0);
    }

    /// Something above everything.
    pub(super) fn above(&mut self, out: &mut Canvas) {
        if out.is_empty() {
            return;
        }
        let last = self.levels.len() - 1;
        let level = last + usize::from(!self.levels[last].hosted.is_empty());
        self.take(out, level);
    }

    /// One item: what lies under its content, the content, and what lies over it.
    pub(super) fn unit(
        &mut self,
        under: &mut Canvas,
        content: Option<(Slot, &SlotContent)>,
        over: &mut Canvas,
    ) {
        let room = content
            .as_ref()
            .and_then(|(slot, _)| slot.clip.mapped_bounds(&item_map(slot)));
        let covered = [under.bounds, room, over.bounds]
            .into_iter()
            .flatten()
            .reduce(joined);
        let Some(covered) = covered else {
            under.commands.clear();
            return;
        };
        let start = self
            .raised
            .iter()
            .filter(|(bounds, _)| overlaps(*bounds, covered))
            .map(|(_, level)| *level)
            .max()
            .unwrap_or(0);
        self.take(under, start);
        let mut level = start;
        if let Some((slot, content)) = content {
            level = self.place(&slot, content, start);
        }
        self.take(over, level);
        if level > 0 {
            self.raised.push((covered, level));
        }
    }

    fn place(&mut self, slot: &Slot, content: &SlotContent, level: usize) -> usize {
        let clip = ClipShape {
            outline: slot.clip.clone(),
            to_view: item_map(slot),
        };
        match content {
            SlotContent::Texture {
                key,
                content_generation,
            } => {
                let mut out = Canvas::new();
                out.clipped(&clip.outline, &clip.to_view, |out| {
                    paint_texture(out, slot, *key, *content_generation);
                });
                self.take(&mut out, level);
                level
            },
            SlotContent::Hosted => {
                self.host(
                    HostedSlot {
                        slot: slot.clone(),
                        clips: vec![clip],
                    },
                    level,
                );
                level + 1
            },
            SlotContent::Frame(frame) => self.embed(slot, &clip, frame, level),
        }
    }

    /// Puts another frame in a slot, with its own layers kept in order.
    fn embed(
        &mut self,
        slot: &Slot,
        clip: &ClipShape,
        frame: &PresentedFrame,
        mut level: usize,
    ) -> usize {
        let Some(open) = clip_to(&clip.outline, &clip.to_view) else {
            return level;
        };
        for layer in &frame.layers {
            match layer {
                Layer::Paint {
                    commands,
                    resources,
                } => {
                    let inner = &frame.commands[commands.clone()];
                    if inner.is_empty() {
                        continue;
                    }
                    let run = self.run(level, resources.clone());
                    run.reserve(inner.len() + 4);
                    run.extend([open.clone(), push_transform(&slot.to_view)]);
                    run.extend_from_slice(inner);
                    run.extend([PaintCmd::PopTransform, PaintCmd::PopClip]);
                },
                Layer::Hosted(index) => {
                    let inner = &frame.hosted[*index];
                    let mut hosted = inner.clone();
                    hosted.slot.to_view = slot.to_view.then(&inner.slot.to_view);
                    for held in &mut hosted.clips {
                        held.to_view = slot.to_view.then(&held.to_view);
                    }
                    hosted.clips.insert(0, clip.clone());
                    self.host(hosted, level);
                    level += 1;
                },
            }
        }
        level
    }

    fn level(&mut self, level: usize) -> &mut Level {
        while self.levels.len() <= level {
            self.levels.push(Level::default());
        }
        &mut self.levels[level]
    }

    fn host(&mut self, hosted: HostedSlot, level: usize) {
        self.level(level).hosted.push(hosted);
    }

    /// The commands to add to at a level, in a run whose resources can be shared.
    fn run(&mut self, level: usize, resources: Option<Arc<Resources>>) -> &mut Vec<PaintCmd> {
        let runs = &mut self.level(level).runs;
        let shared = runs
            .last()
            .is_some_and(|run| match (&run.resources, &resources) {
                (Some(held), Some(wanted)) => Arc::ptr_eq(held, wanted),
                _ => true,
            });
        if !shared {
            runs.push(Run::default());
        }
        if runs.is_empty() {
            runs.push(Run::default());
        }
        let last = runs.len() - 1;
        let run = &mut runs[last];
        if run.resources.is_none() {
            run.resources = resources;
        }
        &mut run.commands
    }

    fn take(&mut self, out: &mut Canvas, level: usize) {
        if !out.is_empty() {
            let own = self.own.clone();
            self.run(level, own).append(&mut out.commands);
        }
        out.bounds = None;
    }

    pub(super) fn finish(self, stamp: FrameStamp) -> PresentedFrame {
        let mut frame = PresentedFrame {
            stamp: Some(stamp),
            ..PresentedFrame::default()
        };
        for level in self.levels {
            for mut run in level.runs {
                let start = frame.commands.len();
                if frame.commands.is_empty() {
                    frame.commands = run.commands;
                } else {
                    frame.commands.append(&mut run.commands);
                }
                if frame.commands.len() > start {
                    frame.layers.push(Layer::Paint {
                        commands: start..frame.commands.len(),
                        resources: run.resources,
                    });
                }
            }
            for hosted in level.hosted {
                frame.layers.push(Layer::Hosted(frame.hosted.len()));
                frame.hosted.push(hosted);
            }
        }
        frame
    }
}

/// From the item's own units to the screen, which the clip is given in.
fn item_map(slot: &Slot) -> crate::geometry::Affine2 {
    let back = Vec2::new(-slot.origin.x, -slot.origin.y);
    slot.to_view
        .then(&crate::geometry::Affine2::placed(1.0, back))
}
