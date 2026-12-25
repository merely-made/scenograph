//! The scenes in the picture.

use std::sync::Arc;

use paint_list_api::ColorF;
use scenery::LiftSource;
use scenery::geometry::{Affine2, Outline};
use scenery::paint::{
    Canvas, Edge, ItemLook, LinkLook, LookSource, PresentedFrame, SceneLooks, TextSource,
};
use sceno::{
    Backdrop, Fold, Footprint, InstanceId, LinkKey, LinkStratum, ProjectedItem, Rect, Region,
    RelationForm, Representation, RoutedRelation, Scene, Size2, SourceRef, StandIn, Transform2,
    Vec2,
};
use scenotime::RelationId;

use crate::text::Font;

fn put(scene: &mut Scene, name: &str, kind: Representation, footprint: Footprint, at: (f32, f32)) {
    let source = scene.intern_source(SourceRef::new("gallery", name));
    scene.items.push(ProjectedItem {
        source,
        space: Scene::WORLD,
        transform: Transform2::translation(at.0, at.1),
        footprint,
        representation: kind,
        layer: 0,
        visible: true,
        hit: None,
        channels: Vec::new(),
    });
}

fn join(scene: &mut Scene, from: u32, to: u32, stratum: Option<LinkStratum>, strength: f32) {
    scene.relations.push(RoutedRelation {
        form: RelationForm::Stroke,
        from: InstanceId(from),
        to: InstanceId(to),
        space: Scene::WORLD,
        points: Vec::new(),
        kind: None,
        weight: None,
        link_key: stratum.map(|stratum| LinkKey::new(stratum, "a", "b")),
        marks: sceno::LinkMarks {
            forward: true,
            ..sceno::LinkMarks::default()
        },
        strength: Some(strength),
    });
}

fn rect(w: f32, h: f32) -> Footprint {
    Footprint::Rect {
        size: Size2::new(w, h),
    }
}

fn polygon(points: &[(f32, f32)]) -> Footprint {
    Footprint::Polygon {
        points: points.iter().map(|&(x, y)| Vec2::new(x, y)).collect(),
    }
}

/// Every representation, body shape, link stratum and mark, and what lies on the ground.
pub fn parts() -> Scene {
    let mut scene = Scene::new();
    let open = |kind: &str| Representation::Open { kind: kind.into() };
    let hexagon = polygon(&[
        (0.0, -18.0),
        (16.0, -9.0),
        (16.0, 9.0),
        (0.0, 18.0),
        (-16.0, 9.0),
        (-16.0, -9.0),
    ]);
    let disc = Footprint::Circle { radius: 16.0 };
    let wave = Footprint::Path {
        points: vec![
            Vec2::new(-40.0, 6.0),
            Vec2::new(-10.0, -8.0),
            Vec2::new(40.0, 6.0),
        ],
        width: 9.0,
    };
    let items = [
        ("glyph", Representation::Glyph, disc.clone(), (60.0, 60.0)),
        ("hexagon", Representation::Glyph, hexagon, (150.0, 60.0)),
        ("path", Representation::Glyph, wave, (240.0, 60.0)),
        (
            "card",
            Representation::Card,
            rect(90.0, 40.0),
            (80.0, 160.0),
        ),
        (
            "snapshot",
            Representation::Snapshot,
            rect(90.0, 40.0),
            (205.0, 160.0),
        ),
        (
            "live pane",
            Representation::LivePane,
            rect(90.0, 40.0),
            (330.0, 160.0),
        ),
        (
            "row in a list",
            open("row"),
            rect(110.0, 20.0),
            (460.0, 40.0),
        ),
        (
            "unknown kind",
            open("hologram"),
            rect(110.0, 40.0),
            (465.0, 100.0),
        ),
        (
            "selected",
            Representation::Card,
            rect(90.0, 40.0),
            (460.0, 170.0),
        ),
        (
            "lifted",
            Representation::Card,
            rect(80.0, 40.0),
            (110.0, 280.0),
        ),
        (
            "a name too long to fit",
            Representation::Card,
            rect(90.0, 40.0),
            (150.0, 300.0),
        ),
        ("one", Representation::Glyph, disc.clone(), (330.0, 270.0)),
        ("two", Representation::Glyph, disc.clone(), (400.0, 270.0)),
        (
            "folded away",
            Representation::Glyph,
            disc.clone(),
            (490.0, 270.0),
        ),
        ("folded too", Representation::Glyph, disc, (510.0, 270.0)),
        (
            "loop",
            Representation::Glyph,
            Footprint::Circle { radius: 16.0 },
            (500.0, 375.0),
        ),
    ];
    for (name, kind, footprint, at) in items {
        put(&mut scene, name, kind, footprint, at);
    }
    link_parts(&mut scene);
    ground_parts(&mut scene);
    scene
}

fn link_parts(scene: &mut Scene) {
    join(scene, 0, 3, Some(LinkStratum::Resource), 0.0);
    join(scene, 1, 4, Some(LinkStratum::Surface), 8.0);
    join(scene, 2, 5, None, 0.0);
    join(scene, 4, 5, Some(LinkStratum::Resource), 2.0);
    join(scene, 4, 5, Some(LinkStratum::Surface), 2.0);
    join(scene, 11, 12, None, 3.0);
    join(scene, 12, 11, None, 3.0);
    join(scene, 15, 15, Some(LinkStratum::Resource), 1.0);
    join(scene, 12, 13, None, 1.0);
    scene.relations[3].marks.opposed = true;
    for index in 0..8_u32 {
        join(scene, 11, 12, None, 0.0);
        let cell = scene.relations.last_mut().expect("just added");
        let (x, y) = (
            330.0 + (index % 4) as f32 * 24.0,
            350.0 + (index / 4) as f32 * 24.0,
        );
        cell.form = RelationForm::MatrixCell;
        cell.marks = sceno::LinkMarks::default();
        cell.weight = Some(index as f32 / 7.0);
        cell.points = [(0.0, 0.0), (22.0, 0.0), (22.0, 22.0), (0.0, 22.0)]
            .map(|(dx, dy)| Vec2::new(x + dx, y + dy))
            .to_vec();
    }
}

fn ground_parts(scene: &mut Scene) {
    scene.folds.push(Fold {
        members: vec![InstanceId(13), InstanceId(14)],
        stand_in: StandIn::Summary {
            label: Some("Fold".into()),
        },
        rule: None,
        boundary: None,
        label: None,
    });
    scene.regions.push(Region {
        members: vec![InstanceId(11), InstanceId(12)],
        space: Scene::WORLD,
        contour: Some(polygon(&[
            (295.0, 220.0),
            (440.0, 220.0),
            (440.0, 318.0),
            (295.0, 318.0),
        ])),
        label: Some("A region".into()),
        confidence: 1.0,
    });
    let source = scene.intern_source(SourceRef::new("gallery", "backdrop"));
    scene.backdrops.push(Backdrop {
        source,
        space: Scene::WORLD,
        transform: Transform2::translation(130.0, 300.0),
        footprint: Footprint::Circle { radius: 95.0 },
        kind: "ground".into(),
        visible: true,
        collidable: false,
    });
}

/// Four linked cards.
pub fn small() -> Scene {
    let mut scene = Scene::new();
    for (index, name) in ["north", "east", "south", "west"].into_iter().enumerate() {
        let at = [(130.0, 30.0), (215.0, 85.0), (130.0, 140.0), (45.0, 85.0)][index];
        put(&mut scene, name, Representation::Card, rect(70.0, 32.0), at);
    }
    for from in 0..4 {
        join(
            &mut scene,
            from,
            (from + 1) % 4,
            Some(LinkStratum::Resource),
            1.0,
        );
    }
    scene
}

/// Two pages, with plain cards over and under them.
pub fn nested() -> Scene {
    let mut scene = Scene::new();
    let card = Representation::Card;
    put(
        &mut scene,
        "behind",
        card.clone(),
        rect(120.0, 60.0),
        (70.0, 130.0),
    );
    put(
        &mut scene,
        "page",
        Representation::LivePane,
        rect(240.0, 300.0),
        (190.0, 200.0),
    );
    put(
        &mut scene,
        "in front",
        card.clone(),
        rect(120.0, 40.0),
        (300.0, 330.0),
    );
    put(
        &mut scene,
        "turned page",
        Representation::LivePane,
        rect(180.0, 220.0),
        (430.0, 190.0),
    );
    put(
        &mut scene,
        "over both",
        card,
        rect(110.0, 40.0),
        (330.0, 90.0),
    );
    scene.items[3].transform.rotate = 0.2;
    join(&mut scene, 0, 3, Some(LinkStratum::Surface), 2.0);
    scene
}

pub const PAGES: [InstanceId; 2] = [InstanceId(1), InstanceId(3)];
pub const INNER: Rect = Rect {
    origin: Vec2 { x: 14.0, y: 120.0 },
    size: Size2 { w: 160.0, h: 105.0 },
};

/// A document: a heading, lines of text, and a scene part of the way down.
pub fn page(size: Size2, font: &Font, scene: &Arc<PresentedFrame>) -> PresentedFrame {
    let ink = ColorF::new(0.13, 0.14, 0.17, 1.0);
    let level = Affine2::placed(1.0, Vec2::new(size.w * 0.5, size.h * 0.5));
    let mut out = Canvas::new();
    let sheet = Outline::Box { size, radius: 0.0 };
    out.outline(
        &sheet,
        &level,
        Some(ColorF::new(0.95, 0.94, 0.91, 1.0)),
        None,
    );
    font.draw("A document", 20.0, Vec2::new(14.0, 14.0), ink, &mut out);
    let lines = [
        "This page is painted by its host",
        "and shown in a slot. The scene below",
        "is another view, two levels down.",
        "",
        "",
        "",
        "",
        "",
        "",
        "Text goes on past the bottom edge",
        "and the slot cuts it off there.",
        "This line may not be seen.",
        "Nor this one.",
        "Nor this.",
    ];
    for (index, line) in lines.into_iter().enumerate() {
        let at = Vec2::new(14.0, 48.0 + index as f32 * 20.0);
        font.draw(line, 13.0, at, ink, &mut out);
    }
    let room = Outline::Box {
        size: INNER.size,
        radius: 6.0,
    };
    let middle = Vec2::new(
        INNER.origin.x + INNER.size.w * 0.5,
        INNER.origin.y + INNER.size.h * 0.5,
    );
    let at = Affine2::placed(1.0, middle);
    let dark = ColorF::new(0.09, 0.10, 0.12, 1.0);
    out.outline(&room, &at, Some(dark), None);
    out.clipped(&room, &at, |out| {
        out.within(&Affine2::placed(1.0, INNER.origin), |out| {
            for (commands, _, _) in scene.paint_layers() {
                let all = Rect::new(Vec2::ZERO, INNER.size);
                out.extend(commands.iter().cloned(), all);
            }
        });
    });
    PresentedFrame::of_commands(out.commands().to_vec(), font.resources())
}

/// The scene's own looks, with one item selected and one pinned.
pub struct Gallery<'a>(pub SceneLooks<'a>);

impl LookSource for Gallery<'_> {
    fn item(&self, instance: InstanceId) -> ItemLook<'_> {
        let mut look = self.0.of(instance);
        let name = look.label.as_ref().map(|label| label.text.to_string());
        match name.as_deref() {
            Some("selected") => look.ring = Some(self.0.style.selected),
            Some("lifted") => look.pinned = true,
            Some("hexagon") => look.edge = Some(Edge::solid(ColorF::WHITE, 2.0)),
            _ => {},
        }
        look
    }

    fn link(&self, relation: RelationId) -> LinkLook {
        LinkLook {
            selected: relation.0 == 1,
            share: (relation.0 == 2).then_some(0.5),
            ..LinkLook::default()
        }
    }
}

/// Holds one item above the ground.
pub struct Lifted;

impl LiftSource for Lifted {
    fn lift(&self, instance: InstanceId) -> f32 {
        if instance == InstanceId(9) { 34.0 } else { 0.0 }
    }
}
