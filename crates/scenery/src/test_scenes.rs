//! Scenes, seeded numbers and a small rasteriser for the tests.

use sceno::{
    Footprint, InstanceId, ProjectedItem, Representation, RoutedRelation, Scene, Size2, SourceRef,
    SpaceId, Transform2, Vec2,
};
use scenotime::{Revision, SceneEpoch, SceneSnapshot, SceneTables};

/// The splitmix64 generator: small, and the same on every host.
pub struct Seeded(u64);

impl Seeded {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, count: usize) -> usize {
        (self.next() % count.max(1) as u64) as usize
    }

    pub fn chance(&mut self, share: f32) -> bool {
        self.range(0.0, 1.0) < share
    }

    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * ((self.next() >> 40) as f32 / (1_u64 << 24) as f32)
    }

    pub fn point(&mut self, reach: f32) -> Vec2 {
        Vec2::new(self.range(-reach, reach), self.range(-reach, reach))
    }
}

pub struct SceneBuilder {
    pub scene: Scene,
}

impl SceneBuilder {
    pub fn new() -> Self {
        Self {
            scene: Scene::new(),
        }
    }

    pub fn item(&mut self, source: &str, footprint: Footprint, x: f32, y: f32) -> InstanceId {
        let source = self.scene.intern_source(SourceRef::new("test", source));
        self.scene.items.push(ProjectedItem {
            source,
            space: Scene::WORLD,
            transform: Transform2::translation(x, y),
            footprint,
            representation: Representation::Card,
            layer: 0,
            visible: true,
            hit: None,
            channels: Vec::new(),
        });
        InstanceId((self.scene.items.len() - 1) as u32)
    }

    pub fn card(&mut self, source: &str, x: f32, y: f32) -> InstanceId {
        let size = Size2::new(20.0, 20.0);
        self.item(source, Footprint::Rect { size }, x, y)
    }

    pub fn at(&mut self, instance: InstanceId) -> &mut ProjectedItem {
        &mut self.scene.items[instance.0 as usize]
    }

    pub fn link(&mut self, from: InstanceId, to: InstanceId) -> usize {
        self.scene.relations.push(RoutedRelation {
            form: sceno::RelationForm::Stroke,
            from,
            to,
            space: Scene::WORLD,
            points: Vec::new(),
            kind: None,
            weight: None,
            link_key: None,
            marks: sceno::LinkMarks::default(),
            strength: None,
        });
        self.scene.relations.len() - 1
    }

    pub fn build(self) -> Scene {
        self.scene
    }
}

pub fn snapshot(scene: Scene) -> SceneSnapshot {
    SceneSnapshot::from_dense(SceneEpoch(1), Revision(1), scene).expect("a sound test scene")
}

pub fn tables(scene: Scene) -> SceneTables {
    snapshot(scene).tables
}

/// A scene of up to a dozen overlapping items of every shape, some nested, turned, scaled,
/// hidden or on another layer.
pub fn crowded(seed: &mut Seeded) -> Scene {
    let mut scene = SceneBuilder::new();
    let nested = scene.scene.push_space(
        Scene::WORLD,
        Transform2 {
            translate: seed.point(40.0),
            scale: seed.range(0.5, 1.6),
            rotate: seed.range(-1.0, 1.0),
        },
        None,
    );
    for index in 0..3 + seed.below(10) {
        let footprint = shape(seed);
        let at = seed.point(70.0);
        let item = scene.item(&format!("s{}", seed.below(6)), footprint, at.x, at.y);
        let space: SpaceId = if seed.chance(0.3) {
            nested
        } else {
            Scene::WORLD
        };
        let rotate = if seed.chance(0.5) {
            seed.range(-3.0, 3.0)
        } else {
            0.0
        };
        let placed = scene.at(item);
        placed.space = space;
        placed.transform.rotate = rotate;
        placed.transform.scale = seed.range(0.6, 1.8);
        placed.layer = seed.below(3) as i16 - 1;
        placed.visible = index == 0 || !seed.chance(0.1);
        if seed.chance(0.2) {
            placed.hit = Some(shape(seed));
        }
    }
    scene.build()
}

pub fn shape(seed: &mut Seeded) -> Footprint {
    match seed.below(4) {
        0 => Footprint::Circle {
            radius: seed.range(8.0, 24.0),
        },
        1 => Footprint::Polygon {
            points: vec![
                Vec2::new(-20.0, -16.0),
                Vec2::new(22.0, -12.0),
                Vec2::new(4.0, 2.0),
                Vec2::new(16.0, 20.0),
                Vec2::new(-18.0, 14.0),
            ],
        },
        _ => Footprint::Rect {
            size: Size2::new(seed.range(14.0, 60.0), seed.range(10.0, 36.0)),
        },
    }
}

/// Paints filled polygons into a grid of ids, knowing nothing of the code under test.
pub struct Raster {
    pub width: usize,
    pub height: usize,
    pub ids: Vec<u32>,
}

pub const EMPTY: u32 = u32::MAX;

impl Raster {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            ids: vec![EMPTY; width * height],
        }
    }

    /// Fills where a pixel's middle is inside by the even-odd rule.
    pub fn fill(&mut self, polygon: &[(f64, f64)], id: u32) {
        for row in 0..self.height {
            let y = row as f64 + 0.5;
            let mut cuts: Vec<f64> = Vec::new();
            for (index, &(ax, ay)) in polygon.iter().enumerate() {
                let (bx, by) = polygon[(index + 1) % polygon.len()];
                if (ay > y) != (by > y) {
                    cuts.push(ax + (y - ay) / (by - ay) * (bx - ax));
                }
            }
            cuts.sort_unstable_by(f64::total_cmp);
            for pair in cuts.as_chunks::<2>().0 {
                let first = (pair[0] - 0.5).ceil().max(0.0) as usize;
                let mut column = first;
                while column < self.width && (column as f64 + 0.5) < pair[1] {
                    self.ids[row * self.width + column] = id;
                    column += 1;
                }
            }
        }
    }

    /// The id at a pixel, when its neighbours agree. Pixels on an outline are left out.
    pub fn settled(&self, column: usize, row: usize) -> Option<u32> {
        if column == 0 || row == 0 || column + 1 >= self.width || row + 1 >= self.height {
            return None;
        }
        let id = self.ids[row * self.width + column];
        let same = (row - 1..=row + 1)
            .all(|y| (column - 1..=column + 1).all(|x| self.ids[y * self.width + x] == id));
        same.then_some(id)
    }
}

/// A footprint as a polygon, with circles cut fine.
pub fn as_polygon(footprint: &Footprint) -> Vec<(f64, f64)> {
    match footprint {
        Footprint::Rect { size } => {
            let (w, h) = (f64::from(size.w) / 2.0, f64::from(size.h) / 2.0);
            vec![(-w, -h), (w, -h), (w, h), (-w, h)]
        },
        Footprint::Circle { radius } => (0..256)
            .map(|step| {
                let (sin, cos) = (f64::from(step) / 256.0 * std::f64::consts::TAU).sin_cos();
                (cos * f64::from(*radius), sin * f64::from(*radius))
            })
            .collect(),
        Footprint::Polygon { points } => points
            .iter()
            .map(|p| (f64::from(p.x), f64::from(p.y)))
            .collect(),
        Footprint::Point | Footprint::Path { .. } => Vec::new(),
    }
}
