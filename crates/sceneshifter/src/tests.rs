use std::collections::BTreeMap;

use scenery::view::ChangeSet;
use scenery::{PositionSource, SceneView, ViewId, ViewInput, ViewSettings};
use sceno::{
    Footprint, Hold, HonoredHold, InstanceId, ProjectedItem, Representation, RoutedRelation, Scene,
    Size2, SourceRef, Transform2, Vec2,
};
use scenotime::{Revision, SceneEpoch, SceneSnapshot, SceneTables};
use seiche::catalog::LawSources;
use seiche::{Axes, ForceSetDescriptor, LawInputsData, NodeKey, Physics, PhysicsLaw, Role};

use super::*;

mod folds;
mod motion;
mod remote;

fn law(law: PhysicsLaw) -> Option<ForceSetDescriptor> {
    Some(ForceSetDescriptor {
        law,
        composition: None,
        overlays: Vec::new(),
        sources: LawSources::bare(),
        inputs: LawInputsData::default(),
        contact_cutoff: None,
    })
}

/// Items at these places, every one linked to the first.
fn star(places: &[(f32, f32)]) -> Scene {
    let mut scene = Scene::new();
    for (index, &(x, y)) in places.iter().enumerate() {
        let source = scene.intern_source(SourceRef::new("test", format!("s{index}")));
        scene.items.push(ProjectedItem {
            source,
            space: Scene::WORLD,
            transform: Transform2::translation(x, y),
            footprint: Footprint::Rect {
                size: Size2::new(20.0, 20.0),
            },
            representation: Representation::Card,
            layer: 0,
            visible: true,
            hit: None,
            channels: Vec::new(),
        });
    }
    for index in 1..places.len() as u32 {
        scene.relations.push(RoutedRelation {
            form: sceno::RelationForm::Stroke,
            from: InstanceId(index),
            to: InstanceId(0),
            space: Scene::WORLD,
            points: Vec::new(),
            kind: None,
            weight: None,
            link_key: None,
            marks: sceno::LinkMarks::default(),
            strength: None,
        });
    }
    scene
}

fn tables(scene: Scene) -> SceneTables {
    SceneSnapshot::from_dense(SceneEpoch(1), Revision(1), scene)
        .expect("a sound test scene")
        .tables
}

fn grid() -> Vec<(f32, f32)> {
    (0..14)
        .map(|i| ((i % 5) as f32 * 40.0, (i / 5) as f32 * 40.0))
        .collect()
}

fn at(shifter: &Shifter, instance: u32) -> Vec2 {
    shifter
        .position(InstanceId(instance))
        .expect("a body for the item")
}

fn near(a: Vec2, b: Vec2, by: f32) -> bool {
    (a.x - b.x).abs() < by && (a.y - b.y).abs() < by
}

fn run(shifter: &mut Shifter, frames: u32) {
    for _ in 0..frames {
        shifter.advance();
    }
}

fn item(instance: u32) -> BodyId {
    BodyId::Item(InstanceId(instance))
}

fn bits(shifter: &Shifter) -> Vec<(u32, u32)> {
    let mut places: Vec<_> = shifter
        .sample()
        .positions
        .into_iter()
        .map(|(id, at)| (id, (at.x.to_bits(), at.y.to_bits())))
        .collect();
    places.sort_unstable();
    places.into_iter().map(|(_, at)| at).collect()
}
