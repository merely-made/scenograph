//! Turning a frame into `paint_list_api` commands. Each item paints as one unit, back to
//! front, in the order clicks are judged by. A [`Painter`] decides what things look like;
//! [`StandardPainter`] draws every mark, link, region and label from the scene alone.

use std::ops::Range;
use std::sync::Arc;

use paint_list_api::{ExternalTextureItem, FontResource, ImageResource, PaintCmd};
use sceno::{Rect, Vec2};

use crate::geometry::{Affine2, ItemGeometry, Outline, rects_meet};
use crate::links::LinkGeometry;
use crate::refs::FrameStamp;
use crate::slots::{Slot, Slots};
use crate::view::{FoldGeometry, GroundShape, SceneView};

mod canvas;
mod levels;
mod looks;
mod standard;
mod style;

pub use canvas::{Canvas, layout_rect, path_of};
pub use looks::{Face, ItemLook, LabelLook, LinkLook, LookSource, SceneLooks};
pub use standard::{StandardPainter, TextSource, link_width, source_color};
pub use style::{Edge, PaintStyle};

use levels::Levels;

/// Fonts and images that commands refer to by key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resources {
    pub fonts: Vec<FontResource>,
    pub images: Vec<ImageResource>,
}

/// What a host puts in a slot when `scenery` does the painting.
#[derive(Clone, Debug, PartialEq)]
pub enum SlotContent {
    /// A painted document or another scene, in its own units.
    Frame(Arc<PresentedFrame>),
    /// Pixels the host's compositor holds, stretched over the slot.
    Texture {
        key: u64,
        content_generation: Option<u64>,
    },
    /// The host draws it itself, between the layers of the frame.
    Hosted,
}

/// A clip on the way from the screen to some content.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipShape {
    pub outline: Outline,
    pub to_view: Affine2,
}

/// Content the host draws, with every clip it lies inside.
#[derive(Clone, Debug, PartialEq)]
pub struct HostedSlot {
    pub slot: Slot,
    pub clips: Vec<ClipShape>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Layer {
    /// A run of the frame's commands and the resources they name.
    Paint {
        commands: Range<usize>,
        resources: Option<Arc<Resources>>,
    },
    /// An entry of the frame's `hosted` list.
    Hosted(usize),
}

/// A painted frame, back to front.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PresentedFrame {
    /// The view frame it was painted from. A plain document has none.
    pub stamp: Option<FrameStamp>,
    pub layers: Vec<Layer>,
    pub commands: Vec<PaintCmd>,
    pub hosted: Vec<HostedSlot>,
}

impl PresentedFrame {
    /// Commands from anywhere, such as a document, as a frame of one layer.
    pub fn of_commands(commands: Vec<PaintCmd>, resources: Option<Arc<Resources>>) -> Self {
        Self {
            stamp: None,
            layers: vec![Layer::Paint {
                commands: 0..commands.len(),
                resources,
            }],
            commands,
            hosted: Vec::new(),
        }
    }

    /// The painted layers with their resources, for a host with no hosted content.
    pub fn paint_layers(
        &self,
    ) -> impl Iterator<Item = (&[PaintCmd], &[FontResource], &[ImageResource])> {
        self.layers.iter().filter_map(|layer| match layer {
            Layer::Paint {
                commands,
                resources,
            } => {
                let (fonts, images) = resources
                    .as_ref()
                    .map_or((&[][..], &[][..]), |held| (&held.fonts, &held.images));
                Some((&self.commands[commands.clone()], fonts, images))
            },
            Layer::Hosted(_) => None,
        })
    }
}

/// What things look like. Every method draws in screen units.
pub trait Painter {
    /// Something flat beneath the items.
    fn ground(&mut self, _shape: &GroundShape, _out: &mut Canvas) {}

    fn link(&mut self, _link: &LinkGeometry, _out: &mut Canvas) {}

    /// The part of an item beneath its content.
    fn item(&mut self, item: &ItemGeometry, out: &mut Canvas);

    /// The part of an item over its content. `filled` says whether a slot fills it.
    fn item_over(&mut self, _item: &ItemGeometry, _filled: bool, _out: &mut Canvas) {}

    fn fold(&mut self, _fold: &FoldGeometry, _out: &mut Canvas) {}

    /// Anything above the whole scene, such as a marquee.
    fn overlay(&mut self, _out: &mut Canvas) {}

    /// The fonts and images the commands above name.
    fn resources(&self) -> Option<Arc<Resources>> {
        None
    }
}

/// Paints the frame a view last presented.
pub fn paint_view(
    view: &SceneView,
    slots: Option<&Slots<SlotContent>>,
    painter: &mut dyn Painter,
) -> PresentedFrame {
    let resources = painter.resources();
    let mut levels = Levels::new(resources);
    let mut out = Canvas::new();
    for shape in view.ground_shapes() {
        painter.ground(shape, &mut out);
    }
    for link in view.links() {
        painter.link(link, &mut out);
    }
    levels.beneath(&mut out);
    for item in view.items_in_view() {
        painter.item(item, &mut out);
        let content = slots.and_then(|slots| {
            Some((
                slots.slot(view, item.instance)?,
                slots.content(view, item.instance)?,
            ))
        });
        let mut over = Canvas::new();
        painter.item_over(item, content.is_some(), &mut over);
        levels.unit(&mut out, content, &mut over);
    }
    for fold in view.folds() {
        painter.fold(fold, &mut out);
        levels.unit(&mut out, None, &mut Canvas::new());
    }
    painter.overlay(&mut out);
    levels.above(&mut out);
    levels.finish(view.stamp())
}

/// Draws a slot's own pixels, for content that needs no layer of its own.
fn paint_texture(out: &mut Canvas, slot: &Slot, key: u64, content_generation: Option<u64>) {
    let room = Rect::new(Vec2::ZERO, slot.allocation);
    let level = slot.to_view.x.y == 0.0 && slot.to_view.y.x == 0.0;
    let item = |bounds: Rect| {
        PaintCmd::DrawExternalTexture(ExternalTextureItem {
            placement: paint_list_api::CommonPlacement::new(layout_rect(bounds)),
            texture_key: key,
            opacity: 1.0,
            content_generation,
        })
    };
    let bounds = slot.to_view.bounds_of(room);
    if level && slot.to_view.x.x > 0.0 && slot.to_view.y.y > 0.0 {
        out.push(item(bounds), bounds);
    } else {
        out.within(&slot.to_view, |out| out.push(item(room), room));
    }
}

fn overlaps(a: Rect, b: Rect) -> bool {
    rects_meet(a, b, 0.0)
}

#[cfg(test)]
mod tests;
