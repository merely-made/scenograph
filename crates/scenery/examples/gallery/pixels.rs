//! Paints a frame into memory on the processor, with no window and no graphics card. The
//! crate's tests use it too.

use netrender::vello_backends::{CpuSession, SparseResourceLimits};
use paint_list_api::{
    ColorF, CommonPlacement, DeviceIntSize, FontResource, ImageResource, LayoutPoint, LayoutRect,
    LayoutTransform, PaintCmd, RectItem, TransformKind, TransformSpec,
};
use paint_list_render::{CompositeLayer, composite_paint_layers};

/// Straight red, green and blue, row by row.
pub struct Pixels {
    pub width: usize,
    pub height: usize,
    pub data: Vec<[u8; 3]>,
}

impl Pixels {
    #[allow(dead_code, reason = "the example only saves")]
    pub fn at(&self, x: usize, y: usize) -> [u8; 3] {
        self.data[y * self.width + x]
    }
}

/// Paints the layers of a frame over a flat colour, `scale` pixels to each unit.
pub fn render<'a>(
    painted: impl Iterator<Item = (&'a [PaintCmd], &'a [FontResource], &'a [ImageResource])>,
    size: (f32, f32),
    scale: f32,
    ground: ColorF,
) -> Pixels {
    let (width, height) = ((size.0 * scale) as usize, (size.1 * scale) as usize);
    let whole = LayoutRect::new(
        LayoutPoint::zero(),
        LayoutPoint::new(width as f32, height as f32),
    );
    let under = [PaintCmd::DrawRect(RectItem {
        placement: CommonPlacement::new(whole),
        color: ground,
    })];
    let scaled = PaintCmd::PushTransform(TransformSpec {
        origin: LayoutPoint::zero(),
        transform: LayoutTransform::scale(scale, scale, 1.0),
        kind: TransformKind::Standard,
    });
    let layers: Vec<_> = painted
        .map(|(commands, fonts, images)| {
            let mut all = vec![scaled.clone()];
            all.extend_from_slice(commands);
            all.push(PaintCmd::PopTransform);
            (all, fonts, images)
        })
        .collect();
    let mut given = vec![CompositeLayer::commands_only(&under)];
    given.extend(
        layers
            .iter()
            .map(|(commands, fonts, images)| CompositeLayer {
                commands,
                fonts,
                images,
            }),
    );
    let viewport = DeviceIntSize::new(width as i32, height as i32);
    let list = composite_paint_layers(viewport, &given).expect("a list the renderer accepts");
    let picture = CpuSession::new(SparseResourceLimits::default())
        .render(&list.scene)
        .expect("a picture");
    let data = picture
        .data()
        .iter()
        .map(|pixel| [pixel.r, pixel.g, pixel.b])
        .collect();
    Pixels {
        width,
        height,
        data,
    }
}
