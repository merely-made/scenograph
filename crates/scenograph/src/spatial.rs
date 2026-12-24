use std::collections::BTreeMap;

use sceno::{Hold, Score, SourceRef, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OccurrenceKey {
    pub source: SourceRef,
    pub occurrence: String,
}

impl Ord for OccurrenceKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (&self.source.adapter, &self.source.id, &self.occurrence).cmp(&(
            &other.source.adapter,
            &other.source.id,
            &other.occurrence,
        ))
    }
}

impl PartialOrd for OccurrenceKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
struct OrderedSource(SourceRef);

impl Ord for OrderedSource {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (&self.0.adapter, &self.0.id).cmp(&(&other.0.adapter, &other.0.id))
    }
}

impl PartialOrd for OrderedSource {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OccurrenceKeyError {
    BlankSourceAdapter,
    BlankSourceId,
    BlankOccurrence,
}

impl std::fmt::Display for OccurrenceKeyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BlankSourceAdapter => f.write_str("occurrence key source adapter is blank"),
            Self::BlankSourceId => f.write_str("occurrence key source id is blank"),
            Self::BlankOccurrence => {
                f.write_str("occurrence key lacks a stable occurrence identity")
            },
        }
    }
}

impl std::error::Error for OccurrenceKeyError {}

impl OccurrenceKey {
    pub fn new(source: SourceRef, occurrence: impl Into<String>) -> Self {
        Self {
            source,
            occurrence: occurrence.into(),
        }
    }

    /// Checks that both the source reference and the occurrence identifier are non-blank.
    ///
    /// # Errors
    ///
    /// Returns [`OccurrenceKeyError`] when `source.adapter`, `source.id`, or `occurrence` is
    /// empty or whitespace-only.
    pub fn validate(&self) -> Result<(), OccurrenceKeyError> {
        if self.source.adapter.trim().is_empty() {
            return Err(OccurrenceKeyError::BlankSourceAdapter);
        }
        if self.source.id.trim().is_empty() {
            return Err(OccurrenceKeyError::BlankSourceId);
        }
        if self.occurrence.trim().is_empty() {
            return Err(OccurrenceKeyError::BlankOccurrence);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PinScope {
    #[default]
    Occurrence,
    Source,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScopedPinError {
    InvalidKey(OccurrenceKeyError),
    NonFiniteCoordinate,
}

impl std::fmt::Display for ScopedPinError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidKey(err) => err.fmt(f),
            Self::NonFiniteCoordinate => f.write_str("pin coordinate must be finite"),
        }
    }
}

impl std::error::Error for ScopedPinError {}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScopedPinBook {
    source_pins: BTreeMap<OrderedSource, Vec2>,
    occurrence_pins: BTreeMap<OccurrenceKey, Vec2>,
}

impl ScopedPinBook {
    pub fn from_score_holds(score: &Score) -> Self {
        let mut book = Self::default();
        for held in &score.holds {
            if held.hold == Hold::Pinned && held.at.x.is_finite() && held.at.y.is_finite() {
                book.source_pins
                    .entry(OrderedSource(held.source.clone()))
                    .or_insert(held.at);
            }
        }
        book
    }

    /// Records a pin for either one occurrence or every appearance of its source.
    ///
    /// # Errors
    ///
    /// Returns [`ScopedPinError`] if `at` is non-finite or if `key` fails validation. An
    /// invalid occurrence identity is refused rather than broadened to a source-wide pin.
    pub fn pin(
        &mut self,
        key: &OccurrenceKey,
        scope: PinScope,
        at: Vec2,
    ) -> Result<(), ScopedPinError> {
        if !at.x.is_finite() || !at.y.is_finite() {
            return Err(ScopedPinError::NonFiniteCoordinate);
        }
        match scope {
            PinScope::Occurrence => {
                key.validate().map_err(ScopedPinError::InvalidKey)?;
                self.occurrence_pins.insert(key.clone(), at);
            },
            PinScope::Source => {
                if key.source.adapter.trim().is_empty() {
                    return Err(ScopedPinError::InvalidKey(
                        OccurrenceKeyError::BlankSourceAdapter,
                    ));
                }
                if key.source.id.trim().is_empty() {
                    return Err(ScopedPinError::InvalidKey(
                        OccurrenceKeyError::BlankSourceId,
                    ));
                }
                self.source_pins
                    .insert(OrderedSource(key.source.clone()), at);
            },
        }
        Ok(())
    }

    pub fn unpin(&mut self, key: &OccurrenceKey, scope: PinScope) -> bool {
        match scope {
            PinScope::Occurrence => self.occurrence_pins.remove(key).is_some(),
            PinScope::Source => self
                .source_pins
                .remove(&OrderedSource(key.source.clone()))
                .is_some(),
        }
    }

    pub fn effective_pin(&self, key: &OccurrenceKey) -> Option<(Vec2, PinScope)> {
        if let Some(&at) = self.occurrence_pins.get(key) {
            return Some((at, PinScope::Occurrence));
        }
        self.source_pins
            .get(&OrderedSource(key.source.clone()))
            .copied()
            .map(|at| (at, PinScope::Source))
    }

    pub fn source_pin_count(&self) -> usize {
        self.source_pins.len()
    }

    pub fn occurrence_pins(&self) -> &BTreeMap<OccurrenceKey, Vec2> {
        &self.occurrence_pins
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CorridorAxes {
    Cardinal4,
    #[default]
    Octant8,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplacementPenalty {
    pub prior_tether: f32,
    pub static_deadzone: f32,
    pub active_horizon: f32,
}

impl Default for DisplacementPenalty {
    fn default() -> Self {
        Self {
            prior_tether: 3.5,
            static_deadzone: 1.2,
            active_horizon: 3.5,
        }
    }
}

impl DisplacementPenalty {
    pub fn sanitized(self) -> Self {
        let defaults = Self::default();
        Self {
            prior_tether: finite_nonneg(self.prior_tether, defaults.prior_tether),
            static_deadzone: finite_nonneg(self.static_deadzone, defaults.static_deadzone),
            active_horizon: finite_nonneg(self.active_horizon, defaults.active_horizon).max(0.5),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IncrementalPlacementSettings {
    pub candidate_sectors: u8,
    pub corridor_axes: CorridorAxes,
    pub crossing_weight: f32,
    pub item_gap: f32,
    pub penalty: DisplacementPenalty,
}

impl Default for IncrementalPlacementSettings {
    fn default() -> Self {
        Self {
            candidate_sectors: 16,
            corridor_axes: CorridorAxes::Octant8,
            crossing_weight: 24.0,
            item_gap: 12.0,
            penalty: DisplacementPenalty::default(),
        }
    }
}

impl IncrementalPlacementSettings {
    pub fn sanitized(self) -> Self {
        let defaults = Self::default();
        Self {
            candidate_sectors: self.candidate_sectors.clamp(4, 64),
            corridor_axes: self.corridor_axes,
            crossing_weight: finite_nonneg(self.crossing_weight, defaults.crossing_weight),
            item_gap: finite_nonneg(self.item_gap, defaults.item_gap),
            penalty: self.penalty.sanitized(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FocusSettings {
    pub ring_gap: f32,
    pub ambient_parting_margin: f32,
    pub max_pulled: usize,
    pub min_affinity: f32,
}

impl Default for FocusSettings {
    fn default() -> Self {
        Self {
            ring_gap: 18.0,
            ambient_parting_margin: 16.0,
            max_pulled: 16,
            min_affinity: 0.35,
        }
    }
}

impl FocusSettings {
    pub fn sanitized(self) -> Self {
        let defaults = Self::default();
        let min_affinity = if self.min_affinity.is_finite() {
            self.min_affinity.clamp(0.0, 1.0)
        } else {
            defaults.min_affinity
        };
        Self {
            ring_gap: finite_nonneg(self.ring_gap, defaults.ring_gap),
            ambient_parting_margin: finite_nonneg(
                self.ambient_parting_margin,
                defaults.ambient_parting_margin,
            ),
            max_pulled: self.max_pulled,
            min_affinity,
        }
    }
}

fn finite_nonneg(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn occurrence_pin_overrides_and_preserves_underlying_source_pin_in_both_orders() {
        let src = SourceRef::new("mere.graph", "node:1");
        let a = OccurrenceKey::new(src.clone(), "cell:left/0");
        let b = OccurrenceKey::new(src, "cell:right/0");

        // Order 1: source pin first, then occurrence override, then update source pin, then remove override.
        let mut book = ScopedPinBook::default();
        book.pin(&a, PinScope::Source, Vec2::new(10.0, 20.0)).unwrap();
        assert_eq!(book.effective_pin(&a), Some((Vec2::new(10.0, 20.0), PinScope::Source)));
        assert_eq!(book.effective_pin(&b), Some((Vec2::new(10.0, 20.0), PinScope::Source)));

        book.pin(&a, PinScope::Occurrence, Vec2::new(90.0, 95.0)).unwrap();
        assert_eq!(
            book.effective_pin(&a),
            Some((Vec2::new(90.0, 95.0), PinScope::Occurrence))
        );
        assert_eq!(book.effective_pin(&b), Some((Vec2::new(10.0, 20.0), PinScope::Source)));

        book.pin(&b, PinScope::Source, Vec2::new(30.0, 40.0)).unwrap();
        assert_eq!(
            book.effective_pin(&a),
            Some((Vec2::new(90.0, 95.0), PinScope::Occurrence)),
            "updating source pin keeps specific override"
        );
        assert_eq!(
            book.effective_pin(&b),
            Some((Vec2::new(30.0, 40.0), PinScope::Source)),
            "sibling follows updated source pin"
        );

        assert!(book.unpin(&a, PinScope::Occurrence));
        assert_eq!(
            book.effective_pin(&a),
            Some((Vec2::new(30.0, 40.0), PinScope::Source)),
            "removing override reveals latest source pin"
        );

        // Order 2: occurrence pin first, then source pin beneath it.
        let mut reverse = ScopedPinBook::default();
        reverse
            .pin(&a, PinScope::Occurrence, Vec2::new(90.0, 95.0))
            .unwrap();
        reverse
            .pin(&a, PinScope::Source, Vec2::new(30.0, 40.0))
            .unwrap();
        assert_eq!(
            reverse.effective_pin(&a),
            Some((Vec2::new(90.0, 95.0), PinScope::Occurrence))
        );
        assert_eq!(
            reverse.effective_pin(&b),
            Some((Vec2::new(30.0, 40.0), PinScope::Source))
        );
        assert!(reverse.unpin(&a, PinScope::Occurrence));
        assert_eq!(
            reverse.effective_pin(&a),
            Some((Vec2::new(30.0, 40.0), PinScope::Source))
        );
    }

    #[test]
    fn blank_occurrence_identity_is_refused_and_never_broadens_to_source() {
        let src = SourceRef::new("mere.graph", "node:1");
        let nameless = OccurrenceKey::new(src.clone(), "   ");
        let sibling = OccurrenceKey::new(src, "occ:2");
        let mut book = ScopedPinBook::default();
        assert_eq!(
            book.pin(&nameless, PinScope::Occurrence, Vec2::new(5.0, 5.0)),
            Err(ScopedPinError::InvalidKey(OccurrenceKeyError::BlankOccurrence))
        );
        assert_eq!(book.effective_pin(&sibling), None);
    }

    #[test]
    fn settings_sanitize_nonfinite_inputs_and_fill_defaults_from_wire() {
        let dirty = IncrementalPlacementSettings {
            candidate_sectors: 1,
            corridor_axes: CorridorAxes::Cardinal4,
            crossing_weight: f32::NAN,
            item_gap: -8.0,
            penalty: DisplacementPenalty {
                prior_tether: f32::INFINITY,
                static_deadzone: -3.0,
                active_horizon: 0.0,
            },
        };
        let clean = dirty.sanitized();
        assert_eq!(clean.candidate_sectors, 4);
        assert_eq!(clean.crossing_weight, 24.0);
        assert_eq!(clean.item_gap, 0.0);
        assert_eq!(clean.penalty.prior_tether, 3.5);
        assert_eq!(clean.penalty.static_deadzone, 0.0);
        assert_eq!(clean.penalty.active_horizon, 0.5);

        let focus = FocusSettings {
            ring_gap: f32::NEG_INFINITY,
            ambient_parting_margin: -4.0,
            max_pulled: 8,
            min_affinity: 2.5,
        }
        .sanitized();
        assert_eq!(focus.ring_gap, 18.0);
        assert_eq!(focus.ambient_parting_margin, 0.0);
        assert_eq!(focus.min_affinity, 1.0);

        let sparse: IncrementalPlacementSettings =
            serde_json::from_str(r#"{"corridor_axes":"cardinal4"}"#).unwrap();
        assert_eq!(sparse.corridor_axes, CorridorAxes::Cardinal4);
        assert_eq!(sparse.candidate_sectors, 16);
    }
}
