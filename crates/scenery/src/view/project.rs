//! The part of a frame that changes with the camera and with motion.

use sceno::{Size2, Vec2};

use super::{Entry, FrameReport, SceneView, ViewInput, key_for};
use crate::camera::Projector;
use crate::cull::in_view;
use crate::geometry::{
    Affine2, ItemGeometry, rect_centred, rect_is_finite, rects_meet, screen_map,
};
use crate::geometry::{Sizing, Stance, grown, rect_between};
use crate::links::{EndPlace, LinkEnd, place_link};

impl SceneView {
    pub(super) fn project(&mut self, input: &ViewInput<'_>) {
        self.report = FrameReport::default();
        self.in_view.clear();
        self.links.clear();
        let Some(projector) = self.camera.projector() else {
            for entry in self.entries.iter_mut().flatten() {
                entry.usable = false;
            }
            self.order.clear();
            self.folds.clear();
            self.stale = true;
            return;
        };
        self.project_items(input, &projector);
        self.project_folds(input, &projector);
        self.project_ground(&projector);
        self.project_links(input, &projector);
    }

    fn project_items(&mut self, input: &ViewInput<'_>, projector: &Projector) {
        let mut unlisted = std::mem::take(&mut self.unlisted);
        let mut unsorted = false;
        for entry in self.entries.iter_mut().flatten() {
            if !entry.shown {
                continue;
            }
            let was_usable = entry.usable;
            place(entry, input, projector);
            unlisted |= entry.usable != was_usable;
            if !entry.usable {
                self.report.unplaced += 1;
                continue;
            }
            let key = key_for(entry, &self.settings, projector);
            unsorted |= key != entry.geometry.key;
            entry.geometry.key = key;
        }
        let entries = &self.entries;
        if unlisted {
            self.order.clear();
            let listed = entries.iter().enumerate().filter_map(|(index, entry)| {
                let entry = entry.as_ref()?;
                (entry.shown && entry.usable).then_some(index as u32)
            });
            self.order.extend(listed);
        }
        if unlisted || unsorted {
            self.order.sort_unstable_by_key(|&index| {
                entries[index as usize]
                    .as_ref()
                    .map(|entry| entry.geometry.key)
            });
        }
        let reach = self.settings.cull_reach * projector.zoom();
        self.in_view
            .extend(self.order.iter().copied().filter(|&index| {
                entries[index as usize]
                    .as_ref()
                    .is_some_and(|entry| in_view(entry.geometry.bounds, self.size, reach))
            }));
        self.report.shown = self.order.len() as u32;
        self.report.in_view = self.in_view.len() as u32;
    }

    fn project_folds(&mut self, input: &ViewInput<'_>, projector: &Projector) {
        let mut folds = std::mem::take(&mut self.folds);
        for (fold, members) in folds.iter_mut().zip(&self.fold_members) {
            match fold.stand_in {
                Some(member) => {
                    if let Some(item) = self.item(member) {
                        fold.ground = item.ground;
                        fold.centre = item.centre();
                        fold.badge = Vec2::new(
                            item.bounds.origin.x + item.bounds.size.w,
                            item.bounds.origin.y,
                        );
                    }
                },
                None => {
                    let places = members.iter().filter_map(|&member| {
                        let rest = self.entry(member)?.placed.translate;
                        let moved = input.motion.and_then(|motion| motion.position(member));
                        Some(moved.unwrap_or(rest))
                    });
                    let (sum, count) = places.fold((Vec2::ZERO, 0.0_f32), |(sum, count), at| {
                        (Vec2::new(sum.x + at.x, sum.y + at.y), count + 1.0)
                    });
                    let count = count.max(1.0);
                    fold.ground = Vec2::new(sum.x / count, sum.y / count);
                    fold.centre = projector.ground(fold.ground);
                    fold.radius = self.settings.fold_radius * projector.zoom();
                    fold.badge =
                        Vec2::new(fold.centre.x + fold.radius, fold.centre.y - fold.radius);
                },
            }
        }
        self.folds = folds;
    }

    fn project_ground(&mut self, projector: &Projector) {
        for shape in &mut self.ground {
            shape.to_screen =
                screen_map(projector, &shape.placed, 0.0, Stance::Ground, Sizing::World);
            shape.bounds = shape
                .outline
                .mapped_bounds(&shape.to_screen)
                .filter(|bounds| rect_is_finite(*bounds))
                .unwrap_or_default();
        }
    }

    fn project_links(&mut self, input: &ViewInput<'_>, projector: &Projector) {
        let whole = rect_centred(
            Vec2::new(self.size.w * 0.5, self.size.h * 0.5),
            Size2::new(self.size.w, self.size.h),
        );
        let reach = self.settings.links.lane.abs() * projector.zoom() + self.settings.link_reach;
        let mut links = std::mem::take(&mut self.links);
        for route in &self.routes {
            let (Some(from), Some(to)) = (self.end_place(route.from), self.end_place(route.to))
            else {
                continue;
            };
            let Some(relation) = input
                .tables
                .relations
                .get(route.relation.0 as usize)
                .and_then(Option::as_ref)
            else {
                continue;
            };
            let straight = relation.points.len() <= 2 && route.from != route.to;
            if straight {
                let ends = rect_between(projector.ground(from.ground), projector.ground(to.ground));
                if !rects_meet(ends, grown(whole, reach), f32::EPSILON) {
                    continue;
                }
            }
            let space = Affine2::from_transform(&route.space);
            let placed = place_link(
                projector,
                route.relation,
                relation,
                &space,
                (from, to),
                route.lane,
                &self.settings.links,
            );
            let Some(link) = placed else { continue };
            let seen = straight
                || crate::links::path_bounds(link.path.points())
                    .is_some_and(|bounds| rects_meet(bounds, grown(whole, reach), f32::EPSILON));
            if seen {
                links.push(link);
            }
        }
        self.links = links;
    }

    /// The map of a shown item to the screen if it stood upright on the plane, with no lift.
    #[cfg(feature = "spatial")]
    pub(crate) fn upright(
        &self,
        instance: sceno::InstanceId,
        projector: &Projector,
    ) -> Option<Affine2> {
        let entry = self.entry(instance)?;
        let placed = Affine2 {
            translate: entry.geometry.ground,
            ..entry.placed
        };
        let sizing = entry.geometry.sizing;
        let map = screen_map(projector, &placed, 0.0, Stance::Upright, sizing);
        map.is_usable().then_some(map)
    }

    fn end_place(&self, end: LinkEnd) -> Option<EndPlace<'_>> {
        match end {
            LinkEnd::Item(instance) => {
                let entry = self.entry(instance).filter(|entry| entry.usable)?;
                let item: &ItemGeometry = &entry.geometry;
                let rest = entry.placed.translate;
                Some(EndPlace {
                    end,
                    ground: item.ground,
                    carried: Vec2::new(item.ground.x - rest.x, item.ground.y - rest.y),
                    item: Some(item),
                    disc: None,
                })
            },
            LinkEnd::Fold(id) => {
                let fold = self.folds.iter().find(|fold| fold.fold == id)?;
                Some(EndPlace {
                    end,
                    ground: fold.ground,
                    carried: Vec2::ZERO,
                    item: None,
                    disc: Some((fold.centre, fold.radius)),
                })
            },
        }
    }
}

fn place(entry: &mut Entry, input: &ViewInput<'_>, projector: &Projector) {
    let instance = entry.geometry.instance;
    let mut placed = entry.placed;
    if let Some(at) = input.motion.and_then(|motion| motion.position(instance))
        && at.x.is_finite()
        && at.y.is_finite()
    {
        placed.translate = at;
    }
    let lift = input.lift.map_or(0.0, |lift| lift.lift(instance));
    entry.geometry.lift = if lift.is_finite() { lift } else { 0.0 };
    entry.usable = entry.geometry.project(projector, &placed);
}
