//! Paints every standard mark, link, region, label and fold, a tilted view of the same
//! scene, and a scene inside a document inside a scene. No window, graph or document engine.
//!
//! `cargo run -p scenery --example gallery -- <font.ttf> <picture.png> [pixels per unit]`

use std::error::Error;
use std::sync::Arc;

use paint_list_api::ColorF;
use scenery::labels::LabelSettings;
use scenery::paint::{
    PaintStyle, PresentedFrame, SceneLooks, SlotContent, StandardPainter, paint_view,
};
use scenery::{
    Camera, SceneView, SlotAnswer, SlotAsk, SlotSettings, SlotWish, Slots, ViewId, ViewInput,
    ViewSettings,
};
use sceno::{Size2, Vec2};
use scenotime::{Revision, SceneEpoch, SceneSnapshot};

mod pixels;
mod scenes;
mod text;

use text::Font;

const PANEL: Size2 = Size2 { w: 560.0, h: 420.0 };

fn view_of(snapshot: &SceneSnapshot, size: Size2, camera: Camera) -> SceneView {
    let mut view = SceneView::new(ViewId::mint(), size, ViewSettings::default());
    view.set_camera(camera);
    view.present(&ViewInput {
        lift: Some(&scenes::Lifted),
        ..ViewInput::new(snapshot.epoch, snapshot.revision, &snapshot.tables)
    });
    view
}

fn painted(
    view: &SceneView,
    snapshot: &SceneSnapshot,
    slots: Option<&Slots<SlotContent>>,
    font: &Font,
) -> PresentedFrame {
    let style = PaintStyle::default();
    let looks = SceneLooks {
        tables: &snapshot.tables,
        style: &style,
        marks: None,
    };
    let own = scenes::Gallery(looks);
    let mut painter = StandardPainter::new(view, &snapshot.tables, &style, &own).with_text(
        view,
        font,
        &LabelSettings::default(),
    );
    paint_view(view, slots, &mut painter)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(font), Some(picture)) = (args.next(), args.next()) else {
        return Err("give a font file and a picture to write".into());
    };
    let scale: f32 = args.next().map_or(Ok(2.0), |given| given.parse())?;
    let font = Font::new(std::fs::read(font)?)?;
    let snapshot = |scene| {
        SceneSnapshot::from_dense(SceneEpoch(1), Revision(1), scene)
            .map_err(|error| format!("{error:?}"))
    };

    let parts = snapshot(scenes::parts())?;
    let flat = view_of(&parts, PANEL, Camera::flat(Vec2::ZERO, 1.0));
    let tilted = view_of(
        &parts,
        PANEL,
        Camera {
            offset: Vec2::new(185.0, 10.0),
            zoom: 0.8,
            yaw: 0.5,
            tilt: 0.55,
        },
    );

    // A scene in a document in a scene, asked for a level at a time.
    let inner = snapshot(scenes::small())?;
    let inner_view = view_of(&inner, scenes::INNER.size, Camera::flat(Vec2::ZERO, 0.6));
    let inner_frame = Arc::new(painted(&inner_view, &inner, None, &font));
    let nested = snapshot(scenes::nested())?;
    let nested_view = view_of(&nested, PANEL, Camera::flat(Vec2::ZERO, 1.0));
    let mut slots = Slots::new(0, SlotSettings::default());
    let wishes: Vec<SlotWish> = scenes::PAGES.map(SlotWish::new).to_vec();
    slots.refresh(&nested_view, &wishes, &mut |ask: &SlotAsk| {
        let page = scenes::page(ask.allocation, &font, &inner_frame);
        SlotAnswer::Content {
            content: SlotContent::Frame(Arc::new(page)),
            measured: None,
        }
    });

    let panels = [
        painted(&flat, &parts, None, &font),
        painted(&tilted, &parts, None, &font),
        painted(&nested_view, &nested, Some(&slots), &font),
    ];
    let ground = ColorF::new(0.09, 0.10, 0.12, 1.0);
    let size = (PANEL.w, PANEL.h);
    let drawn = panels.map(|panel| pixels::render(panel.paint_layers(), size, scale, ground));
    let bytes: Vec<u8> = drawn
        .iter()
        .flat_map(|panel| panel.data.as_flattened().iter().copied())
        .collect();
    let height = drawn.iter().map(|panel| panel.height).sum::<usize>();
    let file = std::io::BufWriter::new(std::fs::File::create(picture)?);
    let mut encoder = png::Encoder::new(file, drawn[0].width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&bytes)?;
    Ok(())
}
