//! The part of a frame that changes only with the scene: outlines, places, folds and routes.

use std::collections::{BTreeMap, HashMap};

use sceno::{Footprint, InstanceId, ProjectedItem, Rect, RelationForm, SpaceId, Vec2};
use scenotime::{BackdropId, RegionId, RelationId, SceneTables};

use super::{
    Entry, FoldGeometry, GroundPart, GroundShape, Route, SceneChanges, SceneView, ViewInput,
};
use crate::geometry::{Affine2, ItemGeometry, Outline, placed_in_world};
use crate::links::{Lane, LinkEnd};
use crate::order::StackKey;

impl SceneView {
    pub(super) fn build(&mut self, input: &ViewInput<'_>, anew: bool) {
        let changes = match input.changes {
            _ if anew => None,
            SceneChanges::All => None,
            SceneChanges::Nothing => return,
            SceneChanges::Some(changes) if changes.structure => None,
            SceneChanges::Some(changes) => Some(changes),
        };
        let Some(changes) = changes else {
            self.build_structure(input.tables);
            self.entries.clear();
            self.entries.resize_with(input.tables.items.len(), || None);
            for index in 0..input.tables.items.len() {
                self.build_entry(input, index);
            }
            self.unlisted = true;
            self.build_ground(input.tables);
            self.build_routes(input);
            return;
        };
        let mut relink = changes.links;
        if !changes.items.is_empty() {
            self.entries.resize_with(input.tables.items.len(), || None);
            for instance in &changes.items {
                let index = instance.0 as usize;
                let was = self.entry(*instance).map(|entry| entry.shown);
                self.build_entry(input, index);
                relink |= was != self.entry(*instance).map(|entry| entry.shown);
            }
            self.unlisted = true;
        }
        if changes.ground || changes.links {
            self.build_ground(input.tables);
        }
        if relink {
            self.build_routes(input);
        }
    }

    fn build_structure(&mut self, tables: &SceneTables) {
        self.spaces = (0..tables.spaces.len())
            .map(|index| tables.space_to_world(SpaceId(index as u32)))
            .collect();
        self.fold_of.clear();
        self.folds.clear();
        self.fold_members.clear();
        for (id, fold) in tables.active_folds() {
            for member in fold.hidden() {
                self.fold_of.entry(member).or_insert(id);
            }
            self.folds.push(FoldGeometry {
                fold: id,
                stand_in: fold.stand_in_member(),
                hidden: fold.hidden_count() as u32,
                ground: Vec2::ZERO,
                centre: Vec2::ZERO,
                radius: 0.0,
                badge: Vec2::ZERO,
            });
            self.fold_members.push(fold.members.clone());
        }
    }

    fn build_entry(&mut self, input: &ViewInput<'_>, index: usize) {
        let instance = InstanceId(index as u32);
        let item = input.tables.items.get(index).and_then(Option::as_ref);
        let order = input.tables.item_order.get(index).copied().flatten();
        let entry = item
            .zip(order)
            .map(|(item, order)| self.entry_for(input, instance, item, order));
        if let Some(slot) = self.entries.get_mut(index) {
            *slot = entry;
        }
    }

    fn entry_for(
        &self,
        input: &ViewInput<'_>,
        instance: InstanceId,
        item: &ProjectedItem,
        order: i32,
    ) -> Entry {
        let space = self.spaces.get(item.space.0 as usize).copied().flatten();
        let placed = space.map(|space| placed_in_world(&space, &item.transform));
        let pose = input
            .marks
            .pose(instance, item)
            .unwrap_or(self.settings.pose);
        let body = input.marks.body(instance, item);
        let body = match pose.size {
            Some(size) => Outline::of_body(body, &Footprint::Rect { size }, pose.corner),
            None => Outline::of_body(body, &item.footprint, pose.corner),
        };
        let placed_or_origin = placed.unwrap_or_default();
        Entry {
            geometry: ItemGeometry {
                instance,
                ground: placed_or_origin.translate,
                lift: 0.0,
                to_screen: Affine2::IDENTITY,
                stance: pose.stance,
                sizing: pose.sizing,
                body,
                hit: item.hit.as_ref().map(Outline::of_footprint),
                bounds: Rect::default(),
                key: StackKey {
                    layer: item.layer,
                    depth: 0,
                    order,
                    instance: instance.0,
                },
            },
            placed: placed_or_origin,
            layer: item.layer,
            order,
            shown: item.visible && placed.is_some() && !self.fold_of.contains_key(&instance),
            usable: false,
        }
    }

    fn build_ground(&mut self, tables: &SceneTables) {
        self.declared = tables.bounds;
        self.ground.clear();
        let shape = |part, outline: Outline, placed: Affine2| GroundShape {
            part,
            outline,
            to_screen: Affine2::IDENTITY,
            bounds: Rect::default(),
            placed,
        };
        let space = |id: SpaceId| self.spaces.get(id.0 as usize).copied().flatten();
        for (index, backdrop) in tables.backdrops.iter().enumerate() {
            let Some(backdrop) = backdrop.as_ref().filter(|backdrop| backdrop.visible) else {
                continue;
            };
            if let Some(space) = space(backdrop.space) {
                self.ground.push(shape(
                    GroundPart::Backdrop(BackdropId(index as u32)),
                    Outline::of_footprint(&backdrop.footprint),
                    placed_in_world(&space, &backdrop.transform),
                ));
            }
        }
        for (index, region) in tables.regions.iter().enumerate() {
            let Some((region, contour)) = region
                .as_ref()
                .and_then(|region| Some((region, region.contour.as_ref()?)))
            else {
                continue;
            };
            if let Some(space) = space(region.space) {
                self.ground.push(shape(
                    GroundPart::Region(RegionId(index as u32)),
                    Outline::of_footprint(contour),
                    Affine2::from_transform(&space),
                ));
            }
        }
        for (index, relation) in tables.relations.iter().enumerate() {
            let Some((relation, cell)) = relation
                .as_ref()
                .and_then(|relation| Some((relation, relation.cell_bounds()?)))
            else {
                continue;
            };
            if let Some(space) = space(relation.space) {
                let middle = crate::geometry::centre_of(cell);
                let placed = Affine2::from_transform(&space).then(&Affine2::placed(1.0, middle));
                self.ground.push(shape(
                    GroundPart::Cell(RelationId(index as u32)),
                    Outline::boxed(cell.size, 0.0),
                    placed,
                ));
            }
        }
    }

    fn build_routes(&mut self, input: &ViewInput<'_>) {
        self.routes.clear();
        let mut lanes: HashMap<(LinkEnd, LinkEnd), u32> = HashMap::new();
        for (index, relation) in input.tables.relations.iter().enumerate() {
            let id = RelationId(index as u32);
            let Some(relation) = relation.as_ref().filter(|relation| {
                relation.form == RelationForm::Stroke && input.marks.shows_link(id, relation)
            }) else {
                continue;
            };
            let (Some(from), Some(to)) = (self.end_of(relation.from), self.end_of(relation.to))
            else {
                continue;
            };
            // A link whose two ends went into one fold is inside it.
            if from == to && relation.from != relation.to {
                continue;
            }
            let space = self.spaces.get(relation.space.0 as usize);
            let Some(space) = space.copied().flatten() else {
                continue;
            };
            let count = lanes.entry((from.min(to), from.max(to))).or_default();
            self.routes.push(Route {
                relation: id,
                from,
                to,
                lane: Lane {
                    index: *count,
                    count: 0,
                },
                space,
            });
            *count += 1;
        }
        for route in &mut self.routes {
            let pair = (route.from.min(route.to), route.from.max(route.to));
            route.lane.count = lanes[&pair];
        }
    }

    /// What a link to this item is drawn to. `None` when nothing stands for it on screen.
    fn end_of(&self, instance: InstanceId) -> Option<LinkEnd> {
        if let Some(&fold) = self.fold_of.get(&instance) {
            let shown = self.folds.iter().find(|shown| shown.fold == fold)?;
            return match shown.stand_in {
                Some(member) => self.shown_item(member),
                None => Some(LinkEnd::Fold(fold)),
            };
        }
        self.shown_item(instance)
    }

    fn shown_item(&self, instance: InstanceId) -> Option<LinkEnd> {
        self.entry(instance)
            .filter(|entry| entry.shown)
            .map(|_| LinkEnd::Item(instance))
    }

    /// The links joining each pair of ends, for a host that lists them.
    pub fn links_by_pair(&self) -> BTreeMap<(LinkEnd, LinkEnd), Vec<RelationId>> {
        let mut out: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for route in &self.routes {
            out.entry((route.from.min(route.to), route.from.max(route.to)))
                .or_default()
                .push(route.relation);
        }
        out
    }
}
