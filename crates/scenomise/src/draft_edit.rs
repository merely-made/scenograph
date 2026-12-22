use scenograph::{
    Appearance, Arrangement, Channel, DynamicsSlot, Encoding, Interaction, ProjectionDraft,
    Provenance, Reading, RevisionEvidence, SourceBinding,
};

use crate::arrangement::with_kind;
use crate::registry::SolverRegistry;

#[derive(Clone, Debug, PartialEq)]
pub enum DraftEdit {
    SetId(String),
    SetLabel(String),
    SetSource(SourceBinding),
    SetReading(Reading),
    SetSort(Vec<scenograph::SortKey>),
    SetFilter(Vec<scenograph::filter::Condition>),
    SetGroup(Vec<scenograph::SortKey>),
    SetEncoding(Encoding),
    SetMarks(scenograph::MarkSlots),
    SetFrame(Option<scenograph::Frame>),
    ApplySwatch(scenograph::swatch::SwatchChoice),
    SetArrangement(Arrangement),
    SetDynamics(Option<DynamicsSlot>),
    ApplyComparison {
        arrangement: Arrangement,
        dynamics: Option<DynamicsSlot>,
    },
    SetInteraction(Interaction),
    SetContexts(Vec<scenograph::contexts::ContextScene>),
    SetAppearance(Appearance),
    SetProvenance(Provenance),
}

impl DraftEdit {
    pub fn apply(self, draft: &mut ProjectionDraft) {
        match self {
            Self::SetId(value) => draft.id = value,
            Self::SetLabel(value) => draft.label = value,
            Self::SetSource(value) => draft.source = value,
            Self::SetReading(value) => draft.reading = value,
            Self::SetSort(value) => draft.reading.sort = value,
            Self::SetFilter(value) => draft.reading.filter = value,
            Self::SetGroup(value) => draft.reading.group = value,
            Self::SetEncoding(value) => draft.encoding = value,
            Self::SetFrame(value) => draft.frame = value,
            Self::ApplySwatch(choice) => choice.apply(draft),
            Self::SetMarks(value) => draft.marks = value,
            Self::SetArrangement(value) => draft.arrangement = value,
            Self::SetDynamics(value) => draft.dynamics = value,
            Self::ApplyComparison {
                arrangement,
                dynamics,
            } => {
                draft.arrangement = arrangement;
                draft.dynamics = dynamics;
            },
            Self::SetContexts(contexts) => draft.marks.contexts = contexts,
            Self::SetInteraction(value) => draft.interaction = value,
            Self::SetAppearance(value) => draft.appearance = value,
            Self::SetProvenance(value) => draft.provenance = value,
        }
    }

    pub fn for_field(
        draft: &ProjectionDraft,
        field: &str,
        value: &str,
        registry: &SolverRegistry,
    ) -> Result<Self, String> {
        let mut draft = draft.clone();
        Ok(match field {
            "frame" => {
                Self::SetFrame(serde_json::from_str(value).map_err(|error| error.to_string())?)
            },
            "marks" => {
                Self::SetMarks(serde_json::from_str(value).map_err(|error| error.to_string())?)
            },
            "dynamics.spec" => Self::SetDynamics(if value.trim().is_empty() {
                None
            } else {
                Some(
                    DynamicsSlot::from_json(1, value).unwrap_or_else(|_| DynamicsSlot {
                        version: 1,
                        spec: value.to_string(),
                    }),
                )
            }),
            "source.authority" => {
                draft.source.authority = value.to_string();
                Self::SetSource(draft.source)
            },
            "source.domain" => {
                draft.source.domain = value.to_string();
                Self::SetSource(draft.source)
            },
            "source.resource" => {
                draft.source.resource = value.to_string();
                Self::SetSource(draft.source)
            },
            "reading.key" => {
                draft.reading.key = value.to_string();
                Self::SetReading(draft.reading)
            },
            "encoding.x" => {
                draft.encoding.x = Channel::Field(value.to_string());
                Self::SetEncoding(draft.encoding)
            },
            "encoding.y" => {
                draft.encoding.y = Channel::Field(value.to_string());
                Self::SetEncoding(draft.encoding)
            },
            "encoding.label" => {
                draft.encoding.label = Some(Channel::Field(value.to_string()));
                Self::SetEncoding(draft.encoding)
            },
            "arrangement.kind" => {
                Self::SetArrangement(with_kind(&draft.arrangement, value, registry))
            },
            "arrangement.direction" => {
                draft.arrangement.direction = value.to_string();
                Self::SetArrangement(draft.arrangement)
            },
            "arrangement.spacing" => {
                draft.arrangement.spacing = value.parse().unwrap_or(0);
                Self::SetArrangement(draft.arrangement)
            },
            "appearance.realization" => {
                draft.appearance.realization = value.to_string();
                Self::SetAppearance(draft.appearance)
            },
            "appearance.title" => {
                draft.appearance.title = value.to_string();
                Self::SetAppearance(draft.appearance)
            },
            "provenance.author" => {
                draft.provenance.author = value.to_string();
                Self::SetProvenance(draft.provenance)
            },
            "provenance.source_revision" => {
                draft.provenance.source_revision = Some(value.into());
                draft.provenance.revision_evidence = RevisionEvidence::PublicGeneration;
                Self::SetProvenance(draft.provenance)
            },
            "provenance.note" => {
                draft.provenance.note = value.to_string();
                Self::SetProvenance(draft.provenance)
            },
            _ => return Err(format!("Unknown projection field: {field}")),
        })
    }
}

#[cfg(test)]
#[path = "draft_edit/tests.rs"]
mod tests;
