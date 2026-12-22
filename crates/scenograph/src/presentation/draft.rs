use super::{
    Condition, Effect, Issue, MAX_RULES, PRESENTATION_RULE_VERSION, PrimitiveKind, Rule, RuleSet,
    Target,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

const RECORD_LIMIT: usize = 1024 * 1024;

fn json(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("validated presentation data serializes")
}

fn unknown(input: &Value, known: &Value, path: &str, issues: &mut Vec<Issue>) {
    match (input, known) {
        (Value::Object(input), Value::Object(known)) => {
            for (key, value) in input {
                let path = format!("{path}.{key}");
                if let Some(known) = known.get(key) {
                    unknown(value, known, &path, issues);
                } else {
                    issues.push(Issue {
                        field: path,
                        message: "unknown property".into(),
                    });
                }
            }
        },
        (Value::Array(input), Value::Array(known)) => {
            for (index, (input, known)) in input.iter().zip(known).enumerate() {
                unknown(input, known, &format!("{path}[{index}]"), issues);
            }
        },
        _ => {},
    }
}

pub fn parse<T: DeserializeOwned + Serialize>(text: &str, path: &str) -> Result<T, Vec<Issue>> {
    let invalid = |message: String| {
        vec![Issue {
            field: path.into(),
            message,
        }]
    };
    if text.len() > RECORD_LIMIT {
        return Err(invalid("input exceeds 1 MiB".into()));
    }
    let input: Value = serde_json::from_str(text).map_err(|e| invalid(e.to_string()))?;
    let value: T = serde_json::from_value(input.clone()).map_err(|e| invalid(e.to_string()))?;
    let mut issues = Vec::new();
    unknown(
        &input,
        &serde_json::to_value(&value).map_err(|e| invalid(e.to_string()))?,
        path,
        &mut issues,
    );
    if issues.is_empty() {
        Ok(value)
    } else {
        Err(issues)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleDraft {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    pub priority: String,
    pub target: String,
    pub condition: String,
    pub effects: String,
}
impl From<&Rule> for RuleDraft {
    fn from(rule: &Rule) -> Self {
        Self {
            id: rule.id.clone(),
            label: rule.label.clone(),
            enabled: rule.enabled,
            priority: rule.priority.to_string(),
            target: json(&rule.target),
            condition: json(&rule.condition),
            effects: json(&rule.effects),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RuleSetDraft {
    pub rules: Vec<RuleDraft>,
}
impl From<&RuleSet> for RuleSetDraft {
    fn from(rules: &RuleSet) -> Self {
        Self {
            rules: rules.rules.iter().map(RuleDraft::from).collect(),
        }
    }
}
impl RuleSetDraft {
    pub fn within_limits(&self) -> bool {
        let size: usize = self
            .rules
            .iter()
            .map(|r| {
                r.id.len()
                    + r.label.len()
                    + r.priority.len()
                    + r.target.len()
                    + r.condition.len()
                    + r.effects.len()
            })
            .sum();
        self.rules.len() <= MAX_RULES && size <= RECORD_LIMIT
    }
    pub fn validate(&self) -> Result<RuleSet, Vec<Issue>> {
        if self.rules.len() > MAX_RULES {
            return Err(vec![Issue {
                field: "rules".into(),
                message: "at most 256 rules are supported".into(),
            }]);
        }
        let mut issues = Vec::new();
        let mut rules = Vec::new();
        for (index, draft) in self.rules.iter().enumerate() {
            let path = format!("rules[{index}]");
            let priority = draft.priority.trim().parse::<i32>().map_err(|_| {
                vec![Issue {
                    field: format!("{path}.priority"),
                    message: "priority must be a signed 32-bit integer".into(),
                }]
            });
            let target = parse::<Target>(&draft.target, &format!("{path}.target"));
            let condition = parse::<Condition>(&draft.condition, &format!("{path}.condition"));
            let effects = parse::<Vec<Effect>>(&draft.effects, &format!("{path}.effects"));
            match (priority, target, condition, effects) {
                (Ok(priority), Ok(target), Ok(condition), Ok(effects)) => rules.push(Rule {
                    id: draft.id.clone(),
                    label: draft.label.clone(),
                    enabled: draft.enabled,
                    priority,
                    target,
                    condition,
                    effects,
                }),
                (priority, target, condition, effects) => {
                    for errors in [priority.err(), target.err(), condition.err(), effects.err()]
                        .into_iter()
                        .flatten()
                    {
                        issues.extend(errors);
                    }
                },
            }
        }
        if !issues.is_empty() {
            return Err(issues);
        }
        let rules = RuleSet {
            version: PRESENTATION_RULE_VERSION,
            rules,
        };
        rules.validate()?;
        Ok(rules)
    }
    pub fn add(&mut self, kind: PrimitiveKind) -> usize {
        let prefix = match kind {
            PrimitiveKind::Node => "node",
            PrimitiveKind::Relation => "link",
            PrimitiveKind::Field => "field",
        };
        let mut number = 1;
        let id = loop {
            let candidate = format!("{prefix}-{number}");
            if !self.rules.iter().any(|r| r.id == candidate) {
                break candidate;
            }
            number += 1;
        };
        let effect = match kind {
            PrimitiveKind::Node => Effect::Details { visible: true },
            PrimitiveKind::Relation => Effect::Provenance { visible: true },
            PrimitiveKind::Field => Effect::RegionGuides { visible: true },
        };
        self.rules.push(RuleDraft::from(&Rule {
            id,
            label: format!("New {prefix} rule"),
            enabled: true,
            priority: 0,
            target: Target {
                kind,
                ids: Default::default(),
            },
            condition: Condition::Always,
            effects: vec![effect],
        }));
        self.rules.len() - 1
    }
}

#[cfg(test)]
#[path = "draft/tests.rs"]
mod tests;
