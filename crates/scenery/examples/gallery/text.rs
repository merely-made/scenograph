//! Lines of text from one font file.

use std::error::Error;
use std::sync::Arc;

use paint_list_api::{
    ColorF, CommonPlacement, FontInstanceKey, FontResource, GlyphInstance, LayoutPoint, PaintCmd,
    TextOptions, TextRunItem,
};
use scenery::paint::{Canvas, Resources, TextSource, layout_rect};
use sceno::{Rect, Size2, Vec2};
use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, MetadataProvider};

pub struct Font {
    data: Arc<Vec<u8>>,
    resources: Arc<Resources>,
}

impl Font {
    pub fn new(data: Vec<u8>) -> Result<Self, Box<dyn Error>> {
        FontRef::new(&data)?;
        let data = Arc::new(data);
        let font = FontResource {
            key: FontInstanceKey::default(),
            data: Arc::clone(&data),
            index: 0,
            axes: Vec::new(),
        };
        let resources = Arc::new(Resources {
            fonts: vec![font],
            images: Vec::new(),
        });
        Ok(Self { data, resources })
    }

    /// Each glyph with how far along it starts, then the whole length and the ascent.
    fn line(&self, text: &str, size: f32) -> (Vec<(u32, f32)>, f32, f32) {
        let font = FontRef::new(&self.data).expect("read once already");
        let (glyphs, room) = (font.charmap(), LocationRef::default());
        let widths = font.glyph_metrics(Size::new(size), room);
        let mut along = 0.0;
        let line = text
            .chars()
            .map(|letter| {
                let glyph = glyphs.map(letter).unwrap_or_default();
                let start = along;
                along += widths.advance_width(glyph).unwrap_or(0.0);
                (glyph.to_u32(), start)
            })
            .collect();
        (line, along, font.metrics(Size::new(size), room).ascent)
    }
}

impl TextSource for Font {
    fn measure(&self, text: &str, size: f32) -> Size2 {
        Size2::new(self.line(text, size).1, size * 1.2)
    }

    fn draw(&self, text: &str, size: f32, at: Vec2, color: ColorF, out: &mut Canvas) {
        let (line, length, ascent) = self.line(text, size);
        let bounds = Rect::new(at, Size2::new(length, size * 1.2));
        let glyphs = line
            .into_iter()
            .map(|(index, along)| GlyphInstance {
                index,
                point: LayoutPoint::new(at.x + along, at.y + ascent),
            })
            .collect();
        let run = TextRunItem {
            placement: CommonPlacement::new(layout_rect(bounds)),
            font_instance: FontInstanceKey::default(),
            font_size: size,
            color,
            glyphs,
            options: TextOptions::default(),
        };
        out.push(PaintCmd::DrawText(run), bounds);
    }

    fn resources(&self) -> Option<Arc<Resources>> {
        Some(Arc::clone(&self.resources))
    }
}
