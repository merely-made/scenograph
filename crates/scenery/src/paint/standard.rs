use std::collections::HashMap;
use std::sync::Arc;

use paint_list_api::{
    AlphaType, ColorF, CommonPlacement, ExternalTextureItem, ImageItem, ImageRendering, PaintCmd,
    PathCommand,
};
use sceno::{InstanceId, LinkStratum, RoutedRelation, Size2, Vec2};
use scenotime::SceneTables;

use super::style::derived_color;
use super::{
    Canvas, Face, ItemLook, LabelLook, LinkLook, LookSource, PaintStyle, Painter, Resources,
    layout_rect, path_of,
};
use crate::camera::Projector;
use crate::geometry::{Affine2, ItemGeometry, Outline, centre_of, length_of, rect_centred};
use crate::labels::{LabelSettings, LabelWish, PlacedLabel, cut_end, place_labels};
use crate::links::{LinkGeometry, along};
use crate::view::{FoldGeometry, GroundPart, GroundShape, SceneView};

/// Measures and draws a line of text. The host brings the fonts.
pub trait TextSource {
    /// Width and height of a line in screen units.
    fn measure(&self, text: &str, size: f32) -> Size2;

    /// Draws a line with its top left corner at `at`.
    fn draw(&self, text: &str, size: f32, at: Vec2, color: ColorF, out: &mut Canvas);

    /// The fonts the drawn commands name.
    fn resources(&self) -> Option<Arc<Resources>> {
        None
    }
}

/// Draws a scene from its tables, a style and the looks a host gives.
pub struct StandardPainter<'a> {
    tables: &'a SceneTables,
    style: &'a PaintStyle,
    looks: &'a dyn LookSource,
    text: Option<&'a dyn TextSource>,
    labels: HashMap<InstanceId, PlacedLabel>,
    projector: Option<Projector>,
}

impl<'a> StandardPainter<'a> {
    pub fn new(
        view: &SceneView,
        tables: &'a SceneTables,
        style: &'a PaintStyle,
        looks: &'a dyn LookSource,
    ) -> Self {
        Self {
            tables,
            style,
            looks,
            text: None,
            labels: HashMap::new(),
            projector: view.projector(),
        }
    }

    /// Adds text, and finds room for the labels that go beside their items.
    #[must_use]
    pub fn with_text(
        mut self,
        view: &SceneView,
        text: &'a dyn TextSource,
        settings: &LabelSettings,
    ) -> Self {
        self.text = Some(text);
        let middle = Vec2::new(view.size().w * 0.5, view.size().h * 0.5);
        let mut wanted: Vec<(u8, f32, &ItemGeometry)> = view
            .items_in_view()
            .filter_map(|item| {
                let label = self.looks.item(item.instance).label?;
                label.beside?;
                let at = centre_of(item.bounds);
                let away = length_of(at.x - middle.x, at.y - middle.y);
                Some((label.rank, away, item))
            })
            .collect();
        wanted.sort_unstable_by(|a, b| {
            (a.0.cmp(&b.0))
                .then(a.1.total_cmp(&b.1))
                .then(a.2.instance.cmp(&b.2.instance))
        });
        let wishes = wanted.into_iter().filter_map(|(_, _, item)| {
            let label = self.looks.item(item.instance).label?;
            Some(LabelWish {
                instance: item.instance,
                body: item.bounds,
                text: text.measure(&label.text, self.style.text_size),
                gap: self.style.text_gap,
                sides: label.beside?,
                squeeze: false,
            })
        });
        self.labels = place_labels(wishes, &[], view.size(), settings)
            .into_iter()
            .map(|label| (label.instance, label))
            .collect();
        self
    }

    /// Where each label beside an item went.
    pub fn labels(&self) -> &HashMap<InstanceId, PlacedLabel> {
        &self.labels
    }

    fn relation(&self, link: &LinkGeometry) -> Option<&RoutedRelation> {
        self.tables
            .relations
            .get(link.relation.0 as usize)?
            .as_ref()
    }

    fn face(face: Face, item: &ItemGeometry, out: &mut Canvas) {
        let Some(bounds) = item.body.bounds() else {
            return;
        };
        out.clipped(&item.body, &item.to_screen, |out| {
            out.within(&item.to_screen, |out| {
                let placement = CommonPlacement::new(layout_rect(bounds));
                let command = match face {
                    Face::Image(image_key) => PaintCmd::DrawImage(ImageItem {
                        placement,
                        image_key,
                        image_rendering: ImageRendering::Auto,
                        alpha_type: AlphaType::Alpha,
                        color: ColorF::WHITE,
                    }),
                    Face::Texture {
                        key,
                        content_generation,
                    } => PaintCmd::DrawExternalTexture(ExternalTextureItem {
                        placement,
                        texture_key: key,
                        opacity: 1.0,
                        content_generation,
                    }),
                };
                out.push(command, bounds);
            });
        });
    }

    /// Writes a label within an item's body, cut to its width and turned with it.
    fn write_inside(&self, item: &ItemGeometry, label: &LabelLook<'_>, out: &mut Canvas) {
        let (Some(text), Some(body)) = (self.text, item.body.bounds()) else {
            return;
        };
        let size = self.style.text_size;
        let gap = self.style.text_gap;
        let whole = text.measure(&label.text, size);
        let room = body.size.w - gap * 2.0;
        if room <= 0.0 || whole.w <= 0.0 || whole.h > body.size.h {
            return;
        }
        let mut line = std::borrow::Cow::Borrowed(label.text.as_ref());
        let mut length = label.text.chars().count();
        while text.measure(&line, size).w > room && length > 1 {
            let share = room / text.measure(&line, size).w;
            length = ((length as f32 * share) as usize).clamp(1, length - 1);
            line = cut_end(&label.text, length);
        }
        let at = Vec2::new(
            body.origin.x + gap,
            body.origin.y + (body.size.h - whole.h) * 0.5,
        );
        out.clipped(&item.body, &item.to_screen, |out| {
            out.within(&item.to_screen, |out| {
                text.draw(&line, size, at, label.color, out);
            });
        });
    }

    fn write_beside(&self, item: &ItemGeometry, label: &LabelLook<'_>, out: &mut Canvas) {
        if let (Some(text), Some(placed)) = (self.text, self.labels.get(&item.instance)) {
            let size = self.style.text_size;
            text.draw(&label.text, size, placed.rect.origin, label.color, out);
        }
    }

    /// Names something on the ground: in its corner, or standing on its highest point when
    /// the view is turned or tilted and it has no level corner.
    fn heading(&self, words: &str, shape: &GroundShape, out: &mut Canvas) {
        let Some(text) = self.text else { return };
        let (size, gap) = (self.style.text_size, self.style.text_gap);
        let corner = shape.bounds.origin;
        let level = self.projector.is_none_or(|view| view.camera().is_flat());
        let at = if level {
            Vec2::new(corner.x + gap, corner.y + gap)
        } else {
            let whole = text.measure(words, size);
            let top = highest_point(&shape.outline, &shape.to_screen).unwrap_or(corner);
            Vec2::new(top.x - whole.w * 0.5, top.y - gap - whole.h)
        };
        text.draw(words, size, at, self.style.text, out);
    }

    fn arrow(&self, points: &[Vec2], share: f32, back: bool, color: ColorF, out: &mut Canvas) {
        let Some((tip, toward)) = along(points, share) else {
            return;
        };
        let turn = if back { -1.0 } else { 1.0 };
        let (ux, uy) = (toward.x * turn, toward.y * turn);
        let (long, half) = (self.style.arrow, self.style.arrow * 0.5);
        for side in [-half, half] {
            let end = Vec2::new(tip.x - ux * long - uy * side, tip.y - uy * long + ux * side);
            out.line(&[tip, end], color, self.style.link_mark_width);
        }
    }

    fn link_marks(
        &self,
        link: &LinkGeometry,
        relation: &RoutedRelation,
        color: ColorF,
        out: &mut Canvas,
    ) {
        let points = link.path.points();
        let (ahead, behind) = if link.is_loop() {
            (0.67, 0.33)
        } else {
            (0.72, 0.28)
        };
        if relation.marks.forward {
            self.arrow(points, ahead, false, color, out);
        }
        if relation.marks.reverse {
            self.arrow(points, behind, true, color, out);
        }
        if relation.marks.opposed
            && let Some((at, toward)) = along(points, 0.5)
        {
            let tick = |by: f32| Vec2::new(at.x - toward.y * by, at.y + toward.x * by);
            out.line(&[tick(-3.0), tick(3.0)], color, 2.0);
        }
    }
}

fn highest_point(outline: &Outline, map: &Affine2) -> Option<Vec2> {
    let path = path_of(outline, map)?;
    let ends = path.commands.iter().filter_map(|command| match command {
        PathCommand::MoveTo(to) | PathCommand::LineTo(to) => Some(*to),
        PathCommand::CurveTo { to, .. } => Some(*to),
        _ => None,
    });
    let top = ends.min_by(|a, b| a.y.total_cmp(&b.y))?;
    Some(Vec2::new(top.x, top.y))
}

/// How wide a link is for its strength.
pub fn link_width(strength: f32, style: &PaintStyle) -> f32 {
    let (least, step) = style.link_width;
    least + libm::log1pf(strength.max(0.0)).min(3.0) * step
}

fn faded(color: ColorF, share: f32) -> ColorF {
    ColorF {
        a: color.a * share.clamp(0.0, 1.0),
        ..color
    }
}

impl Painter for StandardPainter<'_> {
    fn ground(&mut self, shape: &GroundShape, out: &mut Canvas) {
        let style = self.style;
        let mut heading = None;
        let (fill, edge) = match shape.part {
            GroundPart::Backdrop(_) => (style.backdrop, Some(style.backdrop_edge)),
            GroundPart::Region(id) => {
                let region = self.tables.regions.get(id.0 as usize);
                let region = region.and_then(Option::as_ref);
                heading = region.and_then(|region| region.label.as_deref());
                let sure = region.map_or(1.0, |region| region.confidence);
                (faded(style.region, sure), Some(style.region_edge))
            },
            GroundPart::Cell(id) => {
                let cell = self.tables.relations.get(id.0 as usize);
                let weight = cell
                    .and_then(Option::as_ref)
                    .and_then(|cell| cell.weight.or(cell.strength));
                let look = self.looks.link(id);
                let ring = look.selected.then_some(style.selected);
                let color = look.color.unwrap_or(style.cell);
                // The weakest cell stays visible against the ground.
                (
                    faded(color, 0.25 + weight.unwrap_or(1.0).clamp(0.0, 1.0) * 0.75),
                    ring,
                )
            },
        };
        out.outline(&shape.outline, &shape.to_screen, Some(fill), edge);
        if let Some(words) = heading {
            self.heading(words, shape, out);
        }
    }

    fn link(&mut self, link: &LinkGeometry, out: &mut Canvas) {
        let Some(relation) = self.relation(link) else {
            return;
        };
        let LinkLook {
            color,
            selected,
            share,
        } = self.looks.link(link.relation);
        let style = self.style;
        let points = link.path.points();
        let own = match relation.link_key.as_ref().map(|key| key.stratum) {
            Some(LinkStratum::Resource) => style.links[0],
            Some(LinkStratum::Surface) => style.links[1],
            None => style.links[2],
        };
        let color = color.unwrap_or(own);
        if selected {
            out.line(points, style.link_selected.color, style.link_selected.width);
        }
        let share = share.filter(|_| !selected).unwrap_or(1.0);
        if share < 1.0 {
            out.line(points, faded(color, share), 1.0);
            return;
        }
        let strength = relation.strength.or(relation.weight).unwrap_or(0.0);
        out.line(points, color, link_width(strength, style));
        let zoom = self.projector.map_or(1.0, |projector| projector.zoom());
        if zoom >= style.arrows_from_zoom {
            self.link_marks(link, relation, color, out);
        }
    }

    fn item(&mut self, item: &ItemGeometry, out: &mut Canvas) {
        let ItemLook {
            fill, ring, face, ..
        } = self.looks.item(item.instance);
        let style = self.style;
        if item.lift != 0.0
            && let Some(projector) = self.projector
        {
            let stem = [item.foot(&projector), item.centre()];
            out.line(&stem, style.stem.color, style.stem.width);
        }
        if let Some(ring) = ring {
            let gap = (style.ring_gap + ring.width * 0.5) / item.to_screen.stretch();
            out.outline(&item.body.grown(gap), &item.to_screen, None, Some(ring));
        }
        out.outline(&item.body, &item.to_screen, fill, None);
        if let Some(face) = face {
            Self::face(face, item, out);
        }
    }

    fn item_over(&mut self, item: &ItemGeometry, filled: bool, out: &mut Canvas) {
        let ItemLook {
            edge,
            label,
            pinned,
            ..
        } = self.looks.item(item.instance);
        out.outline(&item.body, &item.to_screen, None, edge);
        if let Some(label) = &label {
            if label.beside.is_some() {
                self.write_beside(item, label, out);
            } else if !filled {
                self.write_inside(item, label, out);
            }
        }
        if pinned
            && let Some(corner) = item.body.bounds().map(|bounds| bounds.origin)
            && let Some(edge) = item.body.edge_toward(corner)
        {
            let side = self.style.pin_radius * 2.0;
            let disc = Outline::Ellipse {
                size: Size2::new(side, side),
            };
            let at = Affine2::placed(1.0, item.to_screen.apply(edge));
            out.outline(&disc, &at, Some(self.style.pin), None);
        }
    }

    fn fold(&mut self, fold: &FoldGeometry, out: &mut Canvas) {
        let style = self.style;
        let disc = |radius: f32| Outline::Ellipse {
            size: Size2::new(radius * 2.0, radius * 2.0),
        };
        let write = |words: &str, at: Vec2, out: &mut Canvas| {
            if let Some(text) = self.text {
                let size = text.measure(words, style.text_size);
                let rect = rect_centred(at, size);
                text.draw(words, style.text_size, rect.origin, style.fold_text, out);
            }
        };
        let count = format!("{}", fold.hidden);
        if fold.stand_in.is_some() {
            let at = Affine2::placed(1.0, fold.badge);
            out.outline(&disc(9.0), &at, Some(style.fold), Some(style.fold_edge));
            write(&count, fold.badge, out);
            return;
        }
        let at = Affine2::placed(1.0, fold.centre);
        out.outline(
            &disc(fold.radius),
            &at,
            Some(style.fold),
            Some(style.fold_edge),
        );
        let held = self.tables.folds.get(fold.fold.0 as usize);
        let name = held.and_then(Option::as_ref).and_then(|held| {
            let own = match &held.stand_in {
                sceno::StandIn::Summary { label } => label.as_deref(),
                sceno::StandIn::Member(_) => None,
            };
            own.or(held.label.as_deref())
        });
        match name {
            Some(name) => write(&format!("{name} ({count})"), fold.centre, out),
            None => write(&count, fold.centre, out),
        }
    }

    fn resources(&self) -> Option<Arc<Resources>> {
        self.text.and_then(TextSource::resources)
    }
}

/// The colour a source gets when nothing else gives it one.
pub fn source_color(id: &str, style: &PaintStyle) -> ColorF {
    derived_color(id, style.derived)
}
