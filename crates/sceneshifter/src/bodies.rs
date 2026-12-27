//! Which body stands for which part of a scene.

use std::collections::{BTreeMap, HashMap, HashSet};

use scenery::geometry::placed_in_world;
use sceno::{Hold, InstanceId, ProjectedItem, RoutedRelation, SpaceId, Vec2};
use scenotime::{FoldId, RelationId, SceneTables};
use seiche::NodeKey;

/// What a body stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BodyId {
    Item(InstanceId),
    /// The summary shown for a folded group. Its members ride along with it.
    Fold(FoldId),
}

/// Where a body's Seiche key comes from. Seiche orders bodies by key and seeds one law from
/// it, so a caller with recorded layouts supplies the keys it recorded them with.
#[derive(Default)]
pub enum Keys {
    /// The next number never used by this shifter.
    #[default]
    Assigned,
    Supplied(Box<dyn Fn(BodyId) -> NodeKey>),
}

impl std::fmt::Debug for Keys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Assigned => "Assigned",
            Self::Supplied(_) => "Supplied",
        })
    }
}

/// What a host knows about the bodies that the scene does not say.
pub trait BodySource {
    /// The group a role or a force can be chosen by.
    fn group(&self, _body: BodyId) -> Option<String> {
        None
    }

    /// How the item was held when the scene was solved. A pin the scene reports as honoured
    /// needs no answer here.
    fn hold(&self, _body: BodyId) -> Option<Hold> {
        None
    }

    /// Whether a relation pulls on its two ends.
    fn joins(&self, _relation: RelationId, _link: &RoutedRelation) -> bool {
        true
    }

    /// Where a new body starts. `None` starts it at its place in the scene.
    fn start(&self, _body: BodyId) -> Option<Vec2> {
        None
    }
}

/// Every body as the scene has it.
#[derive(Clone, Copy, Debug, Default)]
pub struct SceneBodies;

impl BodySource for SceneBodies {}

#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub key: NodeKey,
    /// The solved position, in world units.
    pub home: Vec2,
    pub group: Option<String>,
    /// The hold the scene was solved with.
    pub hold: Option<Hold>,
}

/// The bodies of one scene.
#[derive(Debug, Default)]
pub struct Bodies {
    keys: Keys,
    next: usize,
    pub(crate) held: BTreeMap<BodyId, Body>,
    by_key: HashMap<NodeKey, BodyId>,
    /// Folded items, with the fold whose body carries them and their own solved position.
    riders: HashMap<InstanceId, (FoldId, Vec2)>,
    links: Vec<(NodeKey, NodeKey)>,
}

/// What one reading of a scene changed.
#[derive(Debug, Default)]
pub(crate) struct Turnover {
    pub fresh: Vec<BodyId>,
    pub retired: Vec<NodeKey>,
    /// Bodies whose solved position moved.
    pub rehomed: Vec<BodyId>,
}

impl Bodies {
    pub(crate) fn new(keys: Keys) -> Self {
        Self {
            keys,
            ..Self::default()
        }
    }

    /// Read the same bodies, riders and routed links for a host that already
    /// owns a running Seiche controller. Does not start a second simulation.
    pub fn from_tables(tables: &SceneTables, keys: Keys, source: &dyn BodySource) -> Self {
        let mut bodies = Self::new(keys);
        bodies.read(tables, source);
        bodies
    }

    pub fn len(&self) -> usize {
        self.held.len()
    }

    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    pub fn get(&self, body: BodyId) -> Option<&Body> {
        self.held.get(&body)
    }

    pub fn key(&self, body: BodyId) -> Option<NodeKey> {
        self.held.get(&body).map(|held| held.key)
    }

    pub fn of_key(&self, key: NodeKey) -> Option<BodyId> {
        self.by_key.get(&key).copied()
    }

    pub fn iter(&self) -> impl Iterator<Item = (BodyId, &Body)> {
        self.held.iter().map(|(&id, body)| (id, body))
    }

    /// The pairs of bodies that a relation joins, each pair once.
    pub fn links(&self) -> &[(NodeKey, NodeKey)] {
        &self.links
    }

    /// The body an item moves with, and how far the item sits from that body's home.
    pub fn carrier(&self, instance: InstanceId) -> Option<(BodyId, Vec2)> {
        if let Some(&(fold, home)) = self.riders.get(&instance) {
            let body = BodyId::Fold(fold);
            let centre = self.held.get(&body)?.home;
            return Some((body, Vec2::new(home.x - centre.x, home.y - centre.y)));
        }
        let body = BodyId::Item(instance);
        self.held.contains_key(&body).then_some((body, Vec2::ZERO))
    }

    /// Items folded into a summary.
    pub fn riders(&self) -> impl Iterator<Item = InstanceId> {
        self.riders.keys().copied()
    }

    pub(crate) fn clear(&mut self) -> Vec<NodeKey> {
        self.riders.clear();
        self.links.clear();
        self.by_key.clear();
        std::mem::take(&mut self.held)
            .into_values()
            .map(|body| body.key)
            .collect()
    }

    /// Reads the scene again. Bodies already here keep their keys.
    pub(crate) fn read(&mut self, tables: &SceneTables, source: &dyn BodySource) -> Turnover {
        let mut out = Turnover::default();
        let holds: HashMap<InstanceId, Hold> = tables
            .honored_holds
            .iter()
            .map(|honored| (honored.instance, honored.placement.hold))
            .collect();
        let places = Places::of(tables);
        let hidden = self.read_folds(tables, &places);
        let mut live = HashSet::with_capacity(self.held.len());
        let items = places.shown.iter().filter(|(id, _)| !hidden.contains(id));
        for &(instance, home) in items {
            let id = BodyId::Item(instance);
            live.insert(id);
            self.hold(id, home, holds.get(&instance).copied(), source, &mut out);
        }
        for (id, home) in places.summaries(tables) {
            let id = BodyId::Fold(id);
            live.insert(id);
            self.hold(id, home, None, source, &mut out);
        }
        self.held.retain(|id, body| {
            let stays = live.contains(id);
            if !stays {
                self.by_key.remove(&body.key);
                out.retired.push(body.key);
            }
            stays
        });
        self.links = self.read_links(tables, source);
        out
    }

    /// Notes which summary each folded item rides with. Returns the items with no body.
    fn read_folds(&mut self, tables: &SceneTables, places: &Places) -> HashSet<InstanceId> {
        self.riders.clear();
        let mut hidden = HashSet::new();
        for (id, fold) in tables.active_folds() {
            hidden.extend(fold.hidden());
            if fold.stand_in_member().is_none() {
                self.riders.extend(
                    fold.members
                        .iter()
                        .filter_map(|&member| Some((member, (id, places.home(member)?)))),
                );
            }
        }
        hidden
    }

    fn hold(
        &mut self,
        id: BodyId,
        home: Vec2,
        hold: Option<Hold>,
        source: &dyn BodySource,
        out: &mut Turnover,
    ) {
        let group = source.group(id);
        let hold = hold.or_else(|| source.hold(id));
        if let Some(body) = self.held.get_mut(&id) {
            if body.home != home {
                body.home = home;
                out.rehomed.push(id);
            }
            body.group = group;
            body.hold = hold;
            return;
        }
        let key = match &self.keys {
            Keys::Assigned => {
                self.next += 1;
                NodeKey::new(self.next - 1)
            },
            Keys::Supplied(key) => key(id),
        };
        self.by_key.insert(key, id);
        self.held.insert(
            id,
            Body {
                key,
                home,
                group,
                hold,
            },
        );
        out.fresh.push(id);
    }

    fn read_links(&self, tables: &SceneTables, source: &dyn BodySource) -> Vec<(NodeKey, NodeKey)> {
        let stand_ins: HashMap<InstanceId, InstanceId> = tables
            .active_folds()
            .into_iter()
            .filter_map(|(_, fold)| Some((fold, fold.stand_in_member()?)))
            .flat_map(|(fold, shown)| fold.hidden().map(move |member| (member, shown)))
            .collect();
        let end = |instance: InstanceId| {
            let shown = stand_ins.get(&instance).copied().unwrap_or(instance);
            self.key(self.carrier(shown)?.0)
        };
        let mut seen = HashSet::new();
        tables
            .relations
            .iter()
            .enumerate()
            .filter_map(|(index, relation)| {
                let relation = relation.as_ref()?;
                source
                    .joins(RelationId(index as u32), relation)
                    .then_some(())?;
                let (from, to) = (end(relation.from)?, end(relation.to)?);
                let pair = (from.min(to), from.max(to));
                (from != to && seen.insert(pair)).then_some(pair)
            })
            .collect()
    }
}

/// The solved world position of every item.
struct Places {
    homes: Vec<Option<Vec2>>,
    /// Visible items, back to front.
    shown: Vec<(InstanceId, Vec2)>,
}

impl Places {
    fn of(tables: &SceneTables) -> Self {
        let spaces: Vec<_> = (0..tables.spaces.len())
            .map(|index| tables.space_to_world(SpaceId(index as u32)))
            .collect();
        let home = |item: &ProjectedItem| {
            let space = spaces.get(item.space.0 as usize).copied().flatten()?;
            let at = placed_in_world(&space, &item.transform).translate;
            (at.x.is_finite() && at.y.is_finite()).then_some(at)
        };
        let homes: Vec<Option<Vec2>> = tables
            .items
            .iter()
            .map(|item| home(item.as_ref()?))
            .collect();
        let mut shown: Vec<_> = tables
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.as_ref().is_some_and(|item| item.visible))
            .filter_map(|(index, _)| {
                let order = tables.item_order.get(index).copied().flatten()?;
                Some((order, InstanceId(index as u32), homes[index]?))
            })
            .collect();
        shown.sort_unstable_by_key(|&(order, instance, _)| (order, instance));
        Self {
            homes,
            shown: shown.into_iter().map(|(_, id, at)| (id, at)).collect(),
        }
    }

    fn home(&self, instance: InstanceId) -> Option<Vec2> {
        self.homes.get(instance.0 as usize).copied().flatten()
    }

    /// The middle of each folded group that shows a summary.
    fn summaries(&self, tables: &SceneTables) -> Vec<(FoldId, Vec2)> {
        tables
            .active_folds()
            .into_iter()
            .filter(|(_, fold)| fold.stand_in_member().is_none())
            .filter_map(|(id, fold)| {
                let homes = fold.members.iter().filter_map(|&member| self.home(member));
                let (sum, count) = homes.fold((Vec2::ZERO, 0.0_f32), |(sum, count), at| {
                    (Vec2::new(sum.x + at.x, sum.y + at.y), count + 1.0)
                });
                (count > 0.0).then(|| (id, Vec2::new(sum.x / count, sum.y / count)))
            })
            .collect()
    }
}
