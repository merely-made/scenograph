//! What reaches the screen, judged from rendered pixels.

use super::*;
use crate::hit::HitKind;
use crate::slots::Refusal;
use crate::test_scenes::{Seeded, crowded};

fn render(frame: &PresentedFrame, scale: f32) -> pixels::Pixels {
    pixels::render(frame.paint_layers(), (SIZE.w, SIZE.h), scale, GROUND)
}

fn count(picture: &pixels::Pixels, color: [u8; 3]) -> usize {
    picture.data.iter().filter(|&&pixel| pixel == color).count()
}

/// Pixels that differ from the ground within a rectangle of the view.
fn painted(picture: &pixels::Pixels, rect: Rect) -> usize {
    let (left, top) = (
        rect.origin.x.max(0.0) as usize,
        rect.origin.y.max(0.0) as usize,
    );
    let right = ((rect.origin.x + rect.size.w).max(0.0) as usize).min(picture.width);
    let bottom = ((rect.origin.y + rect.size.h).max(0.0) as usize).min(picture.height);
    let rows = (top..bottom).flat_map(|y| (left..right).map(move |x| (x, y)));
    rows.filter(|&(x, y)| picture.at(x, y) != [0, 0, 0]).count()
}

/// One of everything the standard painter knows, and which relations are drawn as strokes
/// and which only by where things are.
struct Parts {
    scene: SceneBuilder,
    items: Vec<InstanceId>,
    strokes: Vec<usize>,
    placed: Vec<usize>,
}

impl Parts {
    fn new() -> Self {
        let mut parts = Self {
            scene: SceneBuilder::new(),
            items: Vec::new(),
            strokes: Vec::new(),
            placed: Vec::new(),
        };
        parts.add_items();
        parts.add_links();
        parts.add_ground();
        parts
    }

    fn add_items(&mut self) {
        let size = Size2::new(50.0, 24.0);
        let kinds = [
            Representation::Glyph,
            Representation::Card,
            Representation::Snapshot,
            Representation::LivePane,
            Representation::Open { kind: "row".into() },
            Representation::Open {
                kind: "unknown".into(),
            },
        ];
        for (index, kind) in kinds.into_iter().enumerate() {
            let (x, y) = ((index % 3) as f32, (index / 3) as f32);
            let shape = Footprint::Rect { size };
            let id = self
                .scene
                .item("words", shape, 40.0 + x * 80.0, 30.0 + y * 60.0);
            self.scene.at(id).representation = kind;
            self.items.push(id);
        }
        let hidden = [
            self.scene.card("hidden", 250.0, 180.0),
            self.scene.card("hidden", 270.0, 180.0),
        ];
        self.scene.scene.folds.push(Fold {
            members: hidden.to_vec(),
            stand_in: StandIn::Summary {
                label: Some("few".into()),
            },
            rule: None,
            boundary: None,
            label: None,
        });
    }

    fn add_links(&mut self) {
        let (scene, items) = (&mut self.scene, &self.items);
        let strata = [
            Some(LinkStratum::Resource),
            Some(LinkStratum::Surface),
            None,
        ];
        for (index, stratum) in strata.into_iter().enumerate() {
            let link = scene.link(items[index], items[index + 3]);
            let relation = &mut scene.scene.relations[link];
            relation.link_key = stratum.map(|stratum| LinkKey::new(stratum, "a", "b"));
            relation.marks.forward = true;
            relation.marks.opposed = index == 1;
            self.strokes.push(link);
        }
        let looped = scene.card("loop", 300.0, 110.0);
        self.strokes.push(scene.link(looped, looped));
        for form in [
            RelationForm::Containment,
            RelationForm::Adjacency,
            RelationForm::Order,
        ] {
            let link = scene.link(items[0], items[5]);
            scene.scene.relations[link].form = form;
            self.placed.push(link);
        }
    }

    fn add_ground(&mut self) {
        let square = |x: f32, y: f32, w: f32, h: f32| {
            [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
                .map(|(x, y)| Vec2::new(x, y))
                .to_vec()
        };
        let scene = &mut self.scene;
        let cell = scene.link(self.items[0], self.items[1]);
        scene.scene.relations[cell].form = RelationForm::MatrixCell;
        scene.scene.relations[cell].weight = Some(0.0);
        scene.scene.relations[cell].points = square(250.0, 20.0, 20.0, 20.0);
        scene.scene.regions.push(Region {
            members: Vec::new(),
            space: Scene::WORLD,
            contour: Some(Footprint::Polygon {
                points: square(20.0, 150.0, 80.0, 70.0),
            }),
            label: Some("named".into()),
            confidence: 1.0,
        });
        let source = scene.scene.intern_source(SourceRef::new("test", "hill"));
        scene.scene.backdrops.push(Backdrop {
            source,
            space: Scene::WORLD,
            transform: Transform2::translation(160.0, 185.0),
            footprint: Footprint::Circle { radius: 30.0 },
            kind: "hill".into(),
            visible: true,
            collidable: false,
        });
    }
}

#[test]
fn every_standard_part_shows_from_the_scene_alone() {
    let Parts {
        scene,
        items,
        strokes,
        placed,
    } = Parts::new();
    let tables = tables(scene.build());
    let view = mounted(&tables, Camera::default());
    let style = PaintStyle::default();
    let looks = SceneLooks {
        tables: &tables,
        style: &style,
        marks: None,
    };
    let mut painter = StandardPainter::new(&view, &tables, &style, &looks).with_text(
        &view,
        &Blocks,
        &LabelSettings::default(),
    );
    let glyph_label = painter.labels()[&items[0]].rect;
    let frame = paint_view(&view, None, &mut painter);
    assert!(balanced_layers(&frame));
    let picture = render(&frame, 1.0);
    for &item in &items {
        let bounds = view.item(item).unwrap().bounds;
        assert!(painted(&picture, bounds) > 100, "item {item:?}");
    }
    assert!(painted(&picture, glyph_label) > 100);
    for link in strokes {
        let shown = view
            .links()
            .iter()
            .find(|shown| shown.relation.0 as usize == link);
        let (at, _) = shown.unwrap().along(0.5).unwrap();
        let near = Rect::new(Vec2::new(at.x - 2.0, at.y - 2.0), Size2::new(5.0, 5.0));
        assert!(painted(&picture, near) > 0, "link {link}");
    }
    for link in placed {
        let shown = view
            .links()
            .iter()
            .any(|shown| shown.relation.0 as usize == link);
        assert!(!shown, "placement alone shows link {link}");
    }
    for ground in view.ground_shapes() {
        assert!(painted(&picture, ground.bounds) > 100, "{:?}", ground.part);
    }
    assert_eq!(view.ground_shapes().len(), 3);
    let [fold] = view.folds() else {
        panic!("one fold");
    };
    assert!(painted(&picture, fold.bounds(0.0)) > 100);
}

/// The item shown at a pixel is the one a click there reaches, at every density. Colours are
/// flat and edges are left out, so nothing depends on how a renderer smooths them.
fn agree(tables: &SceneTables, camera: Camera, scale: f32) -> usize {
    let view = mounted(tables, camera);
    let colors: HashMap<InstanceId, [u8; 3]> = view
        .items()
        .map(|item| {
            let n = item.instance.0 as u8;
            (
                item.instance,
                [40 + n * 13, 255 - n * 11, 60 + (n % 4) * 60],
            )
        })
        .collect();
    let looks = Flat(
        colors
            .iter()
            .map(|(&id, rgb)| {
                let [r, g, b] = rgb.map(|part| f32::from(part) / 255.0);
                (id, ColorF::new(r, g, b, 1.0))
            })
            .collect(),
    );
    let mut painter_view = paint_with(&view, tables, None, &looks);
    // Links would cover the ground between items.
    painter_view.stamp = None;
    let picture = render(&painter_view, scale);
    let mut checked = 0;
    for y in (1..picture.height - 1).step_by(3) {
        for x in (1..picture.width - 1).step_by(3) {
            let pixel = picture.at(x, y);
            let settled = (y - 1..=y + 1)
                .all(|row| (x - 1..=x + 1).all(|column| picture.at(column, row) == pixel));
            if !settled {
                continue;
            }
            let at = Vec2::new((x as f32 + 0.5) / scale, (y as f32 + 0.5) / scale);
            let hit = view
                .target_at(at, &[HitKind::Item])
                .item()
                .map(|item| item.id);
            let shown = (pixel != [0, 0, 0]).then(|| {
                let found = colors.iter().find(|(_, color)| **color == pixel);
                *found.expect("a flat colour of one item").0
            });
            assert_eq!(hit, shown, "at {at:?}, scale {scale}, {camera:?}");
            checked += usize::from(shown.is_some());
        }
    }
    checked
}

#[test]
fn a_click_reaches_what_the_screen_shows_at_every_density() {
    let mut seed = Seeded::new(11);
    let mut checked = 0;
    for round in 0..6 {
        let mut scene = crowded(&mut seed);
        for item in &mut scene.items {
            item.hit = None;
        }
        let tables = tables(scene);
        for scale in [0.75, 1.0, 1.5, 2.0] {
            let camera = Camera {
                offset: Vec2::new(160.0, 120.0),
                zoom: 1.3,
                yaw: round as f32 * 0.7,
                tilt: if round % 2 == 0 { 1.0 } else { 0.55 },
            };
            checked += agree(&tables, camera, scale);
        }
    }
    assert!(checked > 10_000, "{checked}");
}

fn page() -> SlotContent {
    // Larger than any slot, so that its clip is what keeps it in.
    let rect = Rect::new(Vec2::new(-50.0, -50.0), Size2::new(500.0, 500.0));
    SlotContent::Frame(Arc::new(PresentedFrame::of_commands(
        vec![block(rect, MAGENTA)],
        None,
    )))
}

#[test]
fn refused_content_leaves_no_pixel_behind() {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 100.0, 100.0);
    let tables = tables(scene.build());
    let view = mounted(&tables, Camera::default());
    let looks = Flat(HashMap::new());
    for refusal in [Refusal::Denied, Refusal::Withdrawn] {
        let mut slots = Slots::new(0, SlotSettings::default());
        let mut seen = |answer: SlotAnswer<SlotContent>| {
            slots.refresh(&view, &[SlotWish::new(a)], &mut |_: &SlotAsk| {
                answer.clone()
            });
            let frame = paint_with(&view, &tables, Some(&slots), &looks);
            count(&render(&frame, 1.0), [255, 0, 255])
        };
        let allowed = SlotAnswer::Content {
            content: page(),
            measured: None,
        };
        assert_eq!(
            seen(allowed.clone()),
            400,
            "its 20 by 20 room, and nothing outside"
        );
        assert_eq!(seen(SlotAnswer::Refused(refusal)), 0);
        assert_eq!(seen(SlotAnswer::Pending), 0);
        assert_eq!(seen(allowed), 400);
    }
    for (depth, expected) in [(3, 400), (4, 0)] {
        let mut slots = Slots::new(depth, SlotSettings::default());
        slots.refresh(&view, &[SlotWish::new(a)], &mut |_: &SlotAsk| {
            SlotAnswer::Content {
                content: page(),
                measured: None,
            }
        });
        let frame = paint_with(&view, &tables, Some(&slots), &looks);
        assert_eq!(count(&render(&frame, 1.0), [255, 0, 255]), expected);
    }
}

#[test]
fn seated_content_and_plain_bodies_cover_each_other_by_depth() {
    let mut scene = SceneBuilder::new();
    let plain_under = scene.card("under", 92.0, 100.0);
    let seated = scene.card("seated", 100.0, 100.0);
    let plain_over = scene.card("over", 108.0, 100.0);
    let tables = tables(scene.build());
    let looks = Flat(HashMap::from([
        (plain_under, ColorF::new(1.0, 0.0, 0.0, 1.0)),
        (seated, ColorF::new(0.0, 0.0, 1.0, 1.0)),
        (plain_over, ColorF::new(0.0, 1.0, 0.0, 1.0)),
    ]));
    let view = mounted(&tables, Camera::default());
    let mut slots = Slots::new(0, SlotSettings::default());
    slots.refresh(&view, &[SlotWish::new(seated)], &mut |_: &SlotAsk| {
        SlotAnswer::Content {
            content: page(),
            measured: None,
        }
    });
    let picture = render(&paint_with(&view, &tables, Some(&slots), &looks), 1.0);
    for (x, color, item) in [
        (85, [255, 0, 0], plain_under),
        (95, [255, 0, 255], seated),
        (105, [0, 255, 0], plain_over),
        (115, [0, 255, 0], plain_over),
    ] {
        assert_eq!(picture.at(x, 100), color, "at {x}");
        assert_eq!(view.item_at(Vec2::new(x as f32 + 0.5, 100.5)), Some(item));
    }
}
