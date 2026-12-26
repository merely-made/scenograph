//! What each body does when nothing pushes it: go where the forces take it, come home, or
//! stay put.

use std::collections::BTreeMap;

use sceno::{Hold, InstanceId};
use seiche::Role;

use crate::bodies::{Body, BodyId};

/// The role of the same name.
pub fn role_of(hold: Hold) -> Role {
    match hold {
        Hold::Seeded => Role::Seeded,
        Hold::Anchored => Role::Anchored,
        Hold::Pinned => Role::Pinned,
    }
}

/// Which role each body plays. The item's own entry comes first, then the hold the scene was
/// solved with, then its group, then the default.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Roles {
    pub default: Role,
    pub groups: BTreeMap<String, Role>,
    pub items: BTreeMap<InstanceId, Role>,
}

impl Roles {
    pub fn uniform(role: Role) -> Self {
        Self {
            default: role,
            ..Self::default()
        }
    }

    pub fn role(&self, id: BodyId, body: &Body) -> Role {
        let own = match id {
            BodyId::Item(instance) => self.items.get(&instance).copied(),
            BodyId::Fold(_) => None,
        };
        own.or_else(|| body.hold.map(role_of))
            .or_else(|| self.groups.get(body.group.as_ref()?).copied())
            .unwrap_or(self.default)
    }
}
