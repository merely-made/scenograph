use std::collections::HashMap;

use paint_list_api::{ColorF, CommonPlacement, RectItem};
use sceno::{
    Backdrop, Fold, Footprint, InstanceId, LinkKey, LinkStratum, Region, RelationForm,
    Representation, Scene, Size2, SourceRef, StandIn, Transform2,
};
use scenotime::{Revision, SceneEpoch, SceneTables};

use super::*;
use crate::camera::Camera;
use crate::labels::LabelSettings;
use crate::refs::ViewId;
use crate::slots::{SlotAnswer, SlotAsk, SlotSettings, SlotWish};
use crate::test_scenes::{SceneBuilder, tables};
use crate::view::{ViewInput, ViewSettings};

mod layers;
#[path = "../../examples/gallery/pixels.rs"]
mod pixels;
mod seen;

const SIZE: Size2 = Size2 { w: 320.0, h: 240.0 };
const GROUND: ColorF = ColorF::new(0.0, 0.0, 0.0, 1.0);
const MAGENTA: ColorF = ColorF::new(1.0, 0.0, 1.0, 1.0);

fn mounted(tables: &SceneTables, camera: Camera) -> SceneView {
    let mut view = SceneView::new(ViewId(1), SIZE, ViewSettings::default());
    view.set_camera(camera);
    view.present(&ViewInput::new(SceneEpoch(1), Revision(1), tables));
    view
}

/// Text as solid boxes, so the tests need no font.
struct Blocks;

impl TextSource for Blocks {
    fn measure(&self, text: &str, size: f32) -> Size2 {
        Size2::new(text.chars().count() as f32 * size * 0.5, size)
    }

    fn draw(&self, text: &str, size: f32, at: Vec2, color: ColorF, out: &mut Canvas) {
        let rect = Rect::new(at, self.measure(text, size));
        out.push(block(rect, color), rect);
    }
}

fn block(rect: Rect, color: ColorF) -> PaintCmd {
    PaintCmd::DrawRect(RectItem {
        placement: CommonPlacement::new(layout_rect(rect)),
        color,
    })
}

/// One flat colour for each item and nothing else.
struct Flat(HashMap<InstanceId, ColorF>);

impl LookSource for Flat {
    fn item(&self, instance: InstanceId) -> ItemLook<'_> {
        ItemLook {
            fill: self.0.get(&instance).copied(),
            ..ItemLook::default()
        }
    }
}

fn paint_with(
    view: &SceneView,
    tables: &SceneTables,
    slots: Option<&Slots<SlotContent>>,
    looks: &dyn LookSource,
) -> PresentedFrame {
    let style = PaintStyle::default();
    paint_view(
        view,
        slots,
        &mut StandardPainter::new(view, tables, &style, looks),
    )
}

/// How far the pushes run ahead of the pops, which must end level.
fn is_balanced(commands: &[PaintCmd]) -> bool {
    let mut open = Vec::new();
    for command in commands {
        match command {
            PaintCmd::PushClip(_) => open.push('c'),
            PaintCmd::PushTransform(_) => open.push('t'),
            PaintCmd::PopClip if open.pop() != Some('c') => return false,
            PaintCmd::PopTransform if open.pop() != Some('t') => return false,
            _ => {},
        }
    }
    open.is_empty()
}

fn balanced_layers(frame: &PresentedFrame) -> bool {
    frame
        .paint_layers()
        .all(|(commands, _, _)| is_balanced(commands))
}
