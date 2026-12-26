//! Cards around a hill, drawn by the height field at four turns of the camera. The middle
//! of the red card is marked green where a click there selects it and black where it does not.
//!
//! `cargo run -p scenery --example hill --features spatial -- <picture.png>`

use std::collections::HashMap;
use std::error::Error;

use scenery::geometry::{Pose, Stance};
use scenery::spatial::{
    CardFoot, Cover, GroundSource, HeightField, HeightGrid, Line, SpatialProjector, SpatialRenderer,
};
use scenery::{Camera, SceneView, StackRule, Target, ViewId, ViewInput, ViewSettings};
use sceno::{
    Footprint, InstanceId, ProjectedItem, Representation, Scene, Size2, SourceRef, Transform2, Vec2,
};
use scenotime::{RelationId, Revision, SceneEpoch, SceneSnapshot};

const PANEL: Size2 = Size2 { w: 480.0, h: 360.0 };
const PLACES: [(f32, f32); 5] = [
    (0.0, -75.0),
    (80.0, 0.0),
    (0.0, 80.0),
    (-80.0, 0.0),
    (0.0, 0.0),
];
const COLORS: [[u8; 3]; 5] = [
    [220, 70, 60],
    [70, 130, 220],
    [230, 180, 60],
    [150, 90, 200],
    [240, 240, 240],
];

fn scene() -> Scene {
    let mut scene = Scene::new();
    for (index, at) in PLACES.into_iter().enumerate() {
        let source = scene.intern_source(SourceRef::new("hill", index.to_string()));
        scene.items.push(ProjectedItem {
            source,
            space: Scene::WORLD,
            transform: Transform2::translation(at.0, at.1),
            footprint: Footprint::Rect {
                size: Size2::new(26.0, 20.0),
            },
            representation: Representation::Card,
            layer: 0,
            visible: true,
            hit: None,
            channels: Vec::new(),
        });
    }
    scene
}

fn color(cover: Cover, ground: &HeightGrid) -> [u8; 3] {
    match cover {
        Cover::Sky => [22, 25, 30],
        Cover::Card(card) => COLORS[card.0 as usize],
        Cover::Line(_) => [250, 250, 160],
        Cover::Ground(column, row) => {
            let height = ground.column(column, row).map_or(0.0, |it| it.height);
            let shade = 60.0 + height * 1.6 + if (column + row) % 2 == 0 { 8.0 } else { 0.0 };
            [shade * 0.7, shade, shade * 0.6].map(|part| part as u8)
        },
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let picture = std::env::args().nth(1).ok_or("give a picture to write")?;
    let snapshot = SceneSnapshot::from_dense(SceneEpoch(1), Revision(1), scene())
        .map_err(|error| format!("{error:?}"))?;
    let ground = HeightGrid::from_fn(Vec2::new(-110.0, -110.0), 5.0, (44, 44), |at| {
        (70.0 - (at.x * at.x + at.y * at.y).sqrt()).max(0.0)
    });
    let mut field = HeightField::default();
    field.set_ground(&ground);
    let link = Line {
        relation: RelationId(0),
        from: [PLACES[3].0, PLACES[3].1, 4.0],
        to: [PLACES[2].0, PLACES[2].1, 4.0],
        width: 2.0,
    };
    let elevation = HashMap::from([(InstanceId(1), 45.0)]);
    let red = InstanceId(0);

    let mut pixels = Vec::new();
    for turn in 0..4 {
        let settings = ViewSettings {
            stack: StackRule::Depth,
            pose: Pose {
                stance: Stance::Upright,
                ..Pose::default()
            },
            ..ViewSettings::default()
        };
        let mut view = SceneView::new(ViewId::mint(), PANEL, settings);
        view.set_camera(Camera {
            offset: Vec2::new(PANEL.w * 0.5, PANEL.h * 0.6),
            zoom: 1.5,
            yaw: turn as f32 * std::f32::consts::FRAC_PI_4,
            tilt: 0.45,
        });
        view.present(&ViewInput::new(
            snapshot.epoch,
            snapshot.revision,
            &snapshot.tables,
        ));
        let cards = view.cards(&elevation, CardFoot::Edge);
        let drawn = field.frame(&view.spatial(), &cards, std::slice::from_ref(&link))?;
        let mut panel: Vec<[u8; 3]> = drawn
            .covers
            .iter()
            .map(|cover| color(*cover, &ground))
            .collect();

        let projector = SpatialProjector::new(&view.camera()).ok_or("a flat camera")?;
        let card = cards.iter().find(|card| card.instance == red);
        let bounds = card
            .and_then(|card| card.bounds(&projector, ground.height(card.ground)?))
            .ok_or("no red card")?;
        let middle = Vec2::new(
            bounds.origin.x + bounds.size.w * 0.5,
            bounds.origin.y + bounds.size.h * 0.5,
        );
        let target = view.pick_spatial(view.stamp(), middle, &field)?;
        let selects = target == Some(Target::Item(view.item_ref(red)));
        println!("turn {turn}: a click on the red card's middle gives {target:?}");
        for (x, y) in (0..49).map(|index| (index % 7, index / 7)) {
            let at = (middle.y as usize + y - 3) * PANEL.w as usize + middle.x as usize + x - 3;
            panel[at] = if selects { [60, 230, 90] } else { [0, 0, 0] };
        }
        pixels.extend(panel);
    }
    let file = std::io::BufWriter::new(std::fs::File::create(picture)?);
    let mut encoder = png::Encoder::new(file, PANEL.w as u32, PANEL.h as u32 * 4);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()?
        .write_image_data(pixels.as_flattened())?;
    Ok(())
}
