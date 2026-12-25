use std::borrow::Cow;

use paint_list_api::{ColorF, ImageKey};
use sceno::{InstanceId, Representation};
use scenograph::presentation::{NodeMark, Paint, ROW_KIND};
use scenotime::{RelationId, SceneTables};

use super::Edge;
use super::style::{PaintStyle, derived_color};
use crate::labels::{LabelSide, Sides};

/// A picture stretched over an item's body and clipped to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Face {
    Image(ImageKey),
    Texture {
        key: u64,
        content_generation: Option<u64>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct LabelLook<'a> {
    pub text: Cow<'a, str>,
    /// Inside the body, or beside it on one of these sides.
    pub beside: Option<Sides>,
    /// Labels compete for room in this order, lowest first.
    pub rank: u8,
    pub color: ColorF,
}

/// How one item is drawn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemLook<'a> {
    pub fill: Option<ColorF>,
    pub edge: Option<Edge>,
    /// Drawn around the body, for a selection or keyboard focus.
    pub ring: Option<Edge>,
    pub face: Option<Face>,
    pub label: Option<LabelLook<'a>>,
    pub pinned: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LinkLook {
    /// In place of the colour for the link's stratum.
    pub color: Option<ColorF>,
    pub selected: bool,
    /// How much of the link's colour shows. Below one it is a thin plain line.
    pub share: Option<f32>,
}

/// Says how each occurrence is drawn.
pub trait LookSource {
    fn item(&self, instance: InstanceId) -> ItemLook<'_>;

    fn link(&self, _relation: RelationId) -> LinkLook {
        LinkLook::default()
    }
}

/// Looks taken from the scene and its marks, with nothing else to go on. A host's own source
/// can start from [`SceneLooks::of`] and change what it knows better.
#[derive(Clone, Copy)]
pub struct SceneLooks<'a> {
    pub tables: &'a SceneTables,
    pub style: &'a PaintStyle,
    pub marks: Option<&'a std::collections::HashMap<InstanceId, NodeMark>>,
}

impl<'a> SceneLooks<'a> {
    pub fn of(&self, instance: InstanceId) -> ItemLook<'a> {
        let tables = self.tables;
        let Some(item) = tables
            .items
            .get(instance.0 as usize)
            .and_then(Option::as_ref)
        else {
            return ItemLook::default();
        };
        let source = tables
            .sources
            .get(item.source.0 as usize)
            .and_then(Option::as_ref)
            .map_or("", |source| source.id.as_str());
        let mark = self.marks.and_then(|marks| marks.get(&instance));
        let detail = mark.map_or(&item.representation, |mark| &mark.detail);
        let paint = mark.map_or(&Paint::Derived, |mark| &mark.paint);
        let style = self.style;
        let own = derived_color(source, style.derived);
        let label = |beside| {
            (!source.is_empty()).then_some(LabelLook {
                text: Cow::Borrowed(source),
                beside,
                rank: 1,
                color: style.text,
            })
        };
        let framed = |edge| ItemLook {
            fill: Some(style.card),
            edge: Some(edge),
            label: label(None),
            ..ItemLook::default()
        };
        match detail {
            Representation::Glyph => ItemLook {
                fill: Some(match paint {
                    Paint::Bare => style.glyph,
                    _ => own,
                }),
                label: label(Some(Sides::only(LabelSide::Below))),
                ..ItemLook::default()
            },
            Representation::Open { kind } if kind == ROW_KIND => ItemLook {
                label: label(None),
                ..ItemLook::default()
            },
            Representation::Card => framed(match paint {
                Paint::Bare => style.card_edge,
                _ => Edge {
                    color: own,
                    ..style.card_edge
                },
            }),
            Representation::Snapshot | Representation::LivePane => framed(Edge {
                color: own,
                width: style.card_edge.width * 2.0,
                dash: None,
            }),
            // Something this build has no picture for.
            Representation::Open { .. } => framed(Edge {
                color: own,
                dash: Some((4.0, 3.0)),
                ..style.card_edge
            }),
        }
    }
}

impl LookSource for SceneLooks<'_> {
    fn item(&self, instance: InstanceId) -> ItemLook<'_> {
        self.of(instance)
    }
}
