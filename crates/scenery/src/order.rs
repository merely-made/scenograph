//! One order for painting and picking.

use sceno::InstanceId;
use serde::{Deserialize, Serialize};

/// What decides which of two overlapping items is on top.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StackRule {
    /// The scene's own layer and order.
    #[default]
    Authored,
    /// Within a layer, the item nearer the viewer.
    Depth,
}

/// An item's place in the stack, back to front. Fields compare in the order written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StackKey {
    pub layer: i16,
    pub depth: i32,
    pub order: i32,
    pub instance: u32,
}

impl StackKey {
    pub fn new(
        rule: StackRule,
        layer: i16,
        order: i32,
        depth: impl FnOnce() -> i32,
        instance: InstanceId,
    ) -> Self {
        Self {
            layer,
            depth: match rule {
                StackRule::Authored => 0,
                StackRule::Depth => depth(),
            },
            order,
            instance: instance.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer_beats_depth_and_depth_beats_order() {
        let key = |rule, layer, order, depth: i32, id| {
            StackKey::new(rule, layer, order, || depth, InstanceId(id))
        };
        let near = key(StackRule::Depth, 0, 0, 90, 0);
        let later = key(StackRule::Depth, 0, 7, 10, 1);
        let raised = key(StackRule::Depth, 1, 0, -50, 2);
        assert!(near > later && raised > near);
        let authored = |order, id| key(StackRule::Authored, 0, order, 90, id);
        assert_eq!(authored(3, 1).depth, 0);
        assert!(authored(4, 0) > authored(3, 9));
        assert!(authored(3, 9) > authored(3, 8));
    }
}
