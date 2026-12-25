use paint_list_api::ColorF;
use serde::{Deserialize, Serialize};

/// A drawn line around or between things, in screen units.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    pub color: ColorF,
    pub width: f32,
    /// Lengths of dash and gap.
    #[serde(default)]
    pub dash: Option<(f32, f32)>,
}

impl Edge {
    pub fn solid(color: ColorF, width: f32) -> Self {
        Self {
            color,
            width,
            dash: None,
        }
    }
}

/// Colours and sizes the standard painter uses where a look does not say.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaintStyle {
    pub glyph: ColorF,
    pub card: ColorF,
    pub card_edge: Edge,
    /// Lightness and saturation of a colour derived from an item's source.
    pub derived: (f32, f32),
    pub selected: Edge,
    /// Space between a body and the ring around it.
    pub ring_gap: f32,
    pub stem: Edge,
    pub pin: ColorF,
    pub pin_radius: f32,
    /// Links whose stratum is a resource, a surface, or not given.
    pub links: [ColorF; 3],
    /// Width at no strength, then what each step of its logarithm adds, up to three steps.
    pub link_width: (f32, f32),
    pub link_selected: Edge,
    pub arrow: f32,
    pub link_mark_width: f32,
    /// Below this zoom links are drawn without arrows.
    pub arrows_from_zoom: f32,
    pub region: ColorF,
    pub region_edge: Edge,
    pub backdrop: ColorF,
    pub backdrop_edge: Edge,
    pub cell: ColorF,
    pub fold: ColorF,
    pub fold_edge: Edge,
    pub fold_text: ColorF,
    pub text: ColorF,
    pub text_size: f32,
    /// Space between a body and a label beside it, or inside its edge.
    pub text_gap: f32,
}

impl Default for PaintStyle {
    fn default() -> Self {
        let ink = |a: f32| ColorF::new(0.5, 0.5, 0.55, a);
        Self {
            glyph: ColorF::new(0.55, 0.72, 0.92, 1.0),
            card: ColorF::new(0.16, 0.17, 0.20, 1.0),
            card_edge: Edge::solid(ColorF::new(0.42, 0.45, 0.52, 1.0), 1.0),
            derived: (0.55, 0.45),
            selected: Edge::solid(ColorF::new(0.91, 0.59, 0.16, 1.0), 2.0),
            ring_gap: 3.0,
            stem: Edge::solid(ink(0.7), 1.5),
            pin: ColorF::new(0.91, 0.59, 0.16, 1.0),
            pin_radius: 3.0,
            links: [
                ColorF::new(0.55, 0.72, 0.92, 0.82),
                ColorF::new(0.93, 0.70, 0.34, 0.76),
                ink(0.7),
            ],
            link_width: (1.35, 0.55),
            link_selected: Edge::solid(ColorF::new(0.91, 0.59, 0.16, 0.48), 5.0),
            arrow: 7.0,
            link_mark_width: 1.8,
            arrows_from_zoom: 2.0 / 7.0,
            region: ink(0.10),
            region_edge: Edge::solid(ink(0.45), 1.0),
            backdrop: ink(0.16),
            backdrop_edge: Edge::solid(ink(0.35), 1.0),
            cell: ColorF::new(0.55, 0.72, 0.92, 0.85),
            fold: ColorF::new(0.24, 0.26, 0.31, 1.0),
            fold_edge: Edge::solid(ColorF::new(0.55, 0.72, 0.92, 1.0), 1.5),
            fold_text: ColorF::new(0.93, 0.94, 0.96, 1.0),
            text: ColorF::new(0.93, 0.94, 0.96, 1.0),
            text_size: 12.0,
            text_gap: 5.0,
        }
    }
}

/// A steady colour for a name: the same on every host and in every session.
pub(super) fn derived_color(name: &str, (lightness, saturation): (f32, f32)) -> ColorF {
    let mut hash = 0xCBF2_9CE4_8422_2325_u64;
    for byte in name.bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01B3);
    }
    let hue = (hash >> 32) as f32 / u32::MAX as f32 * 6.0;
    let reach = saturation * lightness.min(1.0 - lightness);
    let channel = |shift: f32| {
        let at = (shift + hue * 2.0) % 12.0;
        lightness - reach * (at - 3.0).min(9.0 - at).clamp(-1.0, 1.0)
    };
    ColorF::new(channel(0.0), channel(8.0), channel(4.0), 1.0)
}
