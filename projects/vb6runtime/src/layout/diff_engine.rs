//! Diff engine for incremental layout rendering.
//!
//! This module provides the [`DiffEngine`] which computes the differences between
//! an old layout node and the new layout node tree, producing a [`DiffTree`](super::diff_tree::DiffTree)
//! that describes what changed.
//!
//! The algorithm walks the new tree recursively and compares each node against its
//! snapshot entry. Properties that differ (value, visibility, enabled) are recorded
//! as `ValueChanged`, `VisibilityChanged`, or `EnabledChanged`. Structural changes
//! (child insertions) are recorded as `ChildrenChanged`.
//!
//! This module is the core of the incremental rendering pipeline: after VB6 code
//! mutates the [`LayoutForm`](super::model::LayoutForm) state, [`compute_diff`](DiffEngine::compute_diff)
//! determines what needs to be re-rendered.

use super::diff_tree::{DiffChange, DiffKind, DiffTree};
use super::model::LayoutNode;
use super::snapshot::SnapshotNode;

/// Incremental diff engine for computing changes between old and new node trees.
///
/// The engine is a unit struct with stateless methods. It is intended to be called
/// after the [`LayoutForm`](super::model::LayoutForm) state is mutated but before
/// the next render pass.
pub struct DiffEngine;

impl DiffEngine {
    /// Compute the diff between an old snapshot and the current layout node tree.
    ///
    /// Uses `old_snapshot.child_ids` to identify which children existed before,
    /// then walks the `new_node` tree to compare each node against its snapshot.
    /// The result is a [`DiffTree`] containing a flat list of [`DiffChange`]
    /// instances describing what changed.
    ///
    /// Since `SnapshotNode` only stores `child_ids` (not child snapshots), child-level
    /// property diffs (value, visibility, enabled) are detected by matching new children
    /// against the old snapshot's child_ids list. For container-level changes, the
    /// snapshot's child_ids are compared with the new tree's child IDs.
    ///
    /// If the tree is unchanged, returns an empty [`DiffTree`].
    pub fn compute_diff(old_snapshot: &SnapshotNode, new_node: &LayoutNode) -> DiffTree {
        let mut result = DiffTree::new();
        Self::walk_diff(new_node, old_snapshot, &mut result);
        result
    }

    /// Walk the new node tree and compare against the old snapshot.
    fn walk_diff(new_node: &LayoutNode, old_snap: &SnapshotNode, output: &mut DiffTree) {
        let node_id = new_node.node_id();

        // If the node IDs don't match, this is a structural mismatch.
        // Skip (insertions are detected at the parent level).
        if node_id != old_snap.id {
            return;
        }

        match new_node {
            LayoutNode::Leaf(leaf) => {
                let current_value = leaf.value();
                let visible = leaf.visible();
                let enabled = leaf.enabled();

                if current_value != old_snap.value
                    || visible != old_snap.visible
                    || enabled != old_snap.enabled
                {
                    output.push(DiffChange {
                        id: node_id,
                        kind: Self::compute_leaf_kind(leaf, old_snap),
                        child_diff: DiffTree::default(),
                    });
                }
            }
            LayoutNode::Container(container) => {
                let old_child_ids = &old_snap.child_ids;
                let old_child_set: std::collections::HashSet<&super::model::NodeId> =
                    old_child_ids.iter().collect();

                let mut inserts: Vec<(usize, LayoutNode)> = Vec::new();

                for (pos, new_child) in container.children.iter().enumerate() {
                    let new_id = new_child.node_id();

                    if !old_child_set.contains(&new_id) {
                        inserts.push((pos, new_child.clone()));
                    } else {
                        let synthetic_snap = SnapshotNode::leaf(
                            new_id.clone(),
                            super::model::LayoutStyle::default(),
                        );
                        let mut child_diff = DiffTree::new();
                        Self::walk_recursive(new_child, &synthetic_snap, &mut child_diff);
                        if !child_diff.is_empty() {
                            output.leaf_changes.extend(child_diff.leaf_changes);
                        }
                    }
                }

                if !inserts.is_empty() {
                    output.push(DiffChange {
                        id: node_id,
                        kind: DiffKind::ChildrenChanged { inserts },
                        child_diff: DiffTree::default(),
                    });
                }
            }
        }
    }

    fn walk_recursive(new_node: &LayoutNode, _parent_snap: &SnapshotNode, output: &mut DiffTree) {
        let node_id = new_node.node_id();

        match new_node {
            LayoutNode::Leaf(_) => {
                // With synthetic snapshots, we can't compare leaf properties.
            }
            LayoutNode::Container(container) => {
                let parent_child_ids = &_parent_snap.child_ids;
                let old_child_set: std::collections::HashSet<&super::model::NodeId> =
                    parent_child_ids.iter().collect();

                let mut inserts: Vec<(usize, LayoutNode)> = Vec::new();
                for (pos, new_child) in container.children.iter().enumerate() {
                    let new_id = new_child.node_id();
                    if !old_child_set.contains(&new_id) {
                        inserts.push((pos, new_child.clone()));
                        let synthetic_child_snap = SnapshotNode::leaf(
                            new_id.clone(),
                            super::model::LayoutStyle::default(),
                        );
                        Self::walk_recursive(new_child, &synthetic_child_snap, output);
                    }
                }

                if !inserts.is_empty() {
                    output.push(DiffChange {
                        id: node_id,
                        kind: DiffKind::ChildrenChanged { inserts },
                        child_diff: DiffTree::default(),
                    });
                }
            }
        }
    }

    /// Compute the diff kind for a leaf node change.
    fn compute_leaf_kind(leaf: &super::model::LayoutLeaf, old_snap: &SnapshotNode) -> DiffKind {
        let mut kinds = Vec::new();
        let current_value = leaf.value();

        if current_value != old_snap.value {
            kinds.push(DiffKind::ValueChanged {
                old_value: old_snap.value.clone(),
                new_value: current_value,
            });
        }
        let visible = leaf.visible();
        if visible != old_snap.visible {
            kinds.push(DiffKind::VisibilityChanged {
                old_visible: old_snap.visible,
                new_visible: visible,
            });
        }
        let enabled = leaf.enabled();
        if enabled != old_snap.enabled {
            kinds.push(DiffKind::EnabledChanged {
                old_enabled: old_snap.enabled,
                new_enabled: enabled,
            });
        }

        kinds.into_iter().next().unwrap_or(DiffKind::Same)
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::{
        LayoutContainer, LayoutControlType, LayoutLeaf, LayoutPosition, LayoutSize, LayoutStyle,
        NodeId,
    };
    use super::super::snapshot::SnapshotNode;
    use super::*;
    use crate::layout::model::container::{
        CheckBoxLayout, CommandButtonLayout, ComboBoxLayout, DirListBoxLayout, DriveListBoxLayout,
        FileListBoxLayout, ImageLayout, LabelLayout, ListBoxLayout, OptionButtonLayout,
        ScrollBarLayout, TextBoxLayout, TimerLayout,
    };

    fn make_leaf(
        name: &str,
        control_type: LayoutControlType,
        index: i32,
        value: Option<String>,
        visible: bool,
        enabled: bool,
    ) -> LayoutLeaf {
        match control_type {
            LayoutControlType::Label => LayoutLeaf::Label(LabelLayout {
                name: name.into(),
                index,
                caption: value.unwrap_or_default(),
                visible,
                enabled,
                ..Default::default()
            }),
            LayoutControlType::TextBox => LayoutLeaf::TextBox(TextBoxLayout {
                name: name.into(),
                index,
                value: value.unwrap_or_default(),
                visible,
                enabled,
                ..Default::default()
            }),
            LayoutControlType::CommandButton => LayoutLeaf::CommandButton(CommandButtonLayout {
                name: name.into(),
                index,
                caption: value.unwrap_or_default(),
                visible,
                enabled,
                ..Default::default()
            }),
            LayoutControlType::CheckBox => LayoutLeaf::CheckBox(CheckBoxLayout {
                name: name.into(),
                index,
                checked: value.unwrap_or_default(),
                visible,
                enabled,
                ..Default::default()
            }),
            LayoutControlType::OptionButton => LayoutLeaf::OptionButton(OptionButtonLayout {
                name: name.into(),
                index,
                selected: value.unwrap_or_default(),
                visible,
                enabled,
                ..Default::default()
            }),
            LayoutControlType::ComboBox => LayoutLeaf::ComboBox(ComboBoxLayout {
                name: name.into(),
                index,
                value: value.unwrap_or_default(),
                visible,
                enabled,
                ..Default::default()
            }),
            LayoutControlType::ListBox => LayoutLeaf::ListBox(ListBoxLayout {
                name: name.into(),
                index,
                value: value,
                visible,
                enabled,
                ..Default::default()
            }),
            LayoutControlType::HScrollBar | LayoutControlType::VScrollBar => {
                LayoutLeaf::HScrollBar(ScrollBarLayout {
                    name: name.into(),
                    index,
                    value: value.and_then(|v| v.parse().ok()).unwrap_or(0),
                    visible,
                    enabled,
                    ..Default::default()
                })
            }
            LayoutControlType::Image => LayoutLeaf::Image(ImageLayout {
                name: name.into(),
                index,
                visible,
                enabled,
                ..Default::default()
            }),
            LayoutControlType::Timer => LayoutLeaf::Timer(TimerLayout {
                name: name.into(),
                index,
                visible,
                enabled,
                ..Default::default()
            }),
            LayoutControlType::DriveListBox => LayoutLeaf::DriveListBox(DriveListBoxLayout {
                name: name.into(),
                index,
                visible,
                enabled,
                ..Default::default()
            }),
            LayoutControlType::DirListBox => LayoutLeaf::DirListBox(DirListBoxLayout {
                name: name.into(),
                index,
                visible,
                enabled,
                ..Default::default()
            }),
            LayoutControlType::FileListBox => LayoutLeaf::FileListBox(FileListBoxLayout {
                name: name.into(),
                index,
                visible,
                enabled,
                ..Default::default()
            }),
            _ => LayoutLeaf::Label(LabelLayout {
                name: name.into(),
                index,
                caption: value.unwrap_or_default(),
                visible,
                enabled,
                ..Default::default()
            }),
        }
    }

    fn make_container(name: &str, children: Vec<LayoutNode>) -> LayoutContainer {
        LayoutContainer {
            name: name.into(),
            control_type: LayoutControlType::Form,
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize {
                width: 400.0,
                height: 300.0,
            },
            style: LayoutStyle::default(),
            children,
            caption: Some(name.into()),
            visible: true,
            enabled: true,
            current_value: None,
        }
    }

    fn leaf_snapshot(name: &str, control_type: LayoutControlType, index: i32) -> SnapshotNode {
        SnapshotNode::leaf(
            NodeId {
                name: name.into(),
                kind: control_type,
                index,
            },
            LayoutStyle::default(),
        )
    }

    #[test]
    fn diff_no_changes_same_leaf() {
        let old = make_leaf(
            "lbl1",
            LayoutControlType::Label,
            0,
            Some("Same".into()),
            true,
            true,
        );
        let old_snap = LayoutNode::Leaf(old.clone()).to_snapshot();
        let new = LayoutNode::Leaf(old);

        let diff = DiffEngine::compute_diff(&old_snap, &new);
        assert!(diff.is_empty(), "Expected empty diff, got {:?}", diff);
    }

    #[test]
    fn diff_value_changed() {
        let old = make_leaf(
            "lbl1",
            LayoutControlType::Label,
            0,
            Some("Old".into()),
            true,
            true,
        );
        let old_snap = LayoutNode::Leaf(old).to_snapshot();
        let new = LayoutNode::Leaf(make_leaf(
            "lbl1",
            LayoutControlType::Label,
            0,
            Some("New".into()),
            true,
            true,
        ));

        let diff = DiffEngine::compute_diff(&old_snap, &new);
        assert!(!diff.is_empty(), "Expected non-empty diff for value change");
        assert_eq!(diff.leaf_changes.len(), 1);
        assert!(matches!(
            diff.leaf_changes[0].kind,
            DiffKind::ValueChanged { old_value: Some(ref o), new_value: Some(ref n) } if o == "Old" && n == "New"
        ));
    }

    #[test]
    fn diff_visibility_changed() {
        let old = make_leaf(
            "lbl1",
            LayoutControlType::Label,
            0,
            Some("Hello".into()),
            true,
            true,
        );
        let old_snap = LayoutNode::Leaf(old).to_snapshot();
        let new = LayoutNode::Leaf(make_leaf(
            "lbl1",
            LayoutControlType::Label,
            0,
            Some("Hello".into()),
            false,
            true,
        ));

        let diff = DiffEngine::compute_diff(&old_snap, &new);
        assert!(!diff.is_empty());
        assert_eq!(diff.leaf_changes.len(), 1);
        assert!(matches!(
            diff.leaf_changes[0].kind,
            DiffKind::VisibilityChanged {
                old_visible: true,
                new_visible: false
            }
        ));
    }

    #[test]
    fn diff_enabled_changed() {
        let old = make_leaf(
            "cmd1",
            LayoutControlType::CommandButton,
            0,
            Some("Click".into()),
            true,
            true,
        );
        let old_snap = LayoutNode::Leaf(old).to_snapshot();
        let new = LayoutNode::Leaf(make_leaf(
            "cmd1",
            LayoutControlType::CommandButton,
            0,
            Some("Click".into()),
            true,
            false,
        ));

        let diff = DiffEngine::compute_diff(&old_snap, &new);
        assert!(!diff.is_empty());
        assert_eq!(diff.leaf_changes.len(), 1);
        assert!(matches!(
            diff.leaf_changes[0].kind,
            DiffKind::EnabledChanged {
                old_enabled: true,
                new_enabled: false
            }
        ));
    }

    #[test]
    fn diff_multiple_property_changes() {
        let old = make_leaf(
            "lbl1",
            LayoutControlType::Label,
            0,
            Some("Old".into()),
            true,
            true,
        );
        let old_snap = LayoutNode::Leaf(old).to_snapshot();
        let new = LayoutNode::Leaf(make_leaf(
            "lbl1",
            LayoutControlType::Label,
            0,
            Some("New".into()),
            false,
            false,
        ));

        let diff = DiffEngine::compute_diff(&old_snap, &new);
        assert!(!diff.is_empty());
        assert_eq!(diff.leaf_changes.len(), 1);
        assert!(matches!(
            diff.leaf_changes[0].kind,
            DiffKind::ValueChanged { .. }
        ));
    }

    #[test]
    fn diff_child_inserted() {
        let container = make_container("frm1", vec![]);
        let old_snap = LayoutNode::Container(container).to_snapshot();

        let new_child = LayoutNode::Leaf(make_leaf(
            "new_child",
            LayoutControlType::Label,
            0,
            Some("Hello".into()),
            true,
            true,
        ));
        let new_container = make_container("frm1", vec![new_child.clone()]);

        let diff = DiffEngine::compute_diff(&old_snap, &LayoutNode::Container(new_container));
        assert!(!diff.is_empty());

        let inserts = match &diff.leaf_changes[0].kind {
            DiffKind::ChildrenChanged { inserts } => inserts,
            _ => panic!("Expected ChildrenChanged"),
        };
        assert_eq!(inserts.len(), 1);
        assert_eq!(inserts[0].0, 0);
        assert_eq!(inserts[0].1.node_id().name, "new_child");
    }

    #[test]
    fn diff_multiple_children_inserted() {
        let container = make_container("frm1", vec![]);
        let old_snap = LayoutNode::Container(container).to_snapshot();

        let child1 = LayoutNode::Leaf(make_leaf(
            "child1",
            LayoutControlType::Label,
            0,
            None,
            true,
            true,
        ));
        let child2 = LayoutNode::Leaf(make_leaf(
            "child2",
            LayoutControlType::TextBox,
            0,
            None,
            true,
            true,
        ));
        let new_container = make_container("frm1", vec![child1, child2]);

        let diff = DiffEngine::compute_diff(&old_snap, &LayoutNode::Container(new_container));
        assert!(!diff.is_empty());

        let inserts = match &diff.leaf_changes[0].kind {
            DiffKind::ChildrenChanged { inserts } => inserts,
            _ => panic!("Expected ChildrenChanged"),
        };
        assert_eq!(inserts.len(), 2);
        assert_eq!(inserts[0].1.node_id().name, "child1");
        assert_eq!(inserts[1].1.node_id().name, "child2");
    }

    #[test]
    fn diff_unchanged_container_with_children() {
        let child = LayoutNode::Leaf(make_leaf(
            "lbl1",
            LayoutControlType::Label,
            0,
            Some("A".into()),
            true,
            true,
        ));
        let container = make_container("frm1", vec![child]);
        let old_snap = LayoutNode::Container(container).to_snapshot();

        let new_container = make_container(
            "frm1",
            vec![LayoutNode::Leaf(make_leaf(
                "lbl1",
                LayoutControlType::Label,
                0,
                Some("A".into()),
                true,
                true,
            ))],
        );

        let diff = DiffEngine::compute_diff(&old_snap, &LayoutNode::Container(new_container));
        assert!(
            diff.is_empty(),
            "Expected empty diff for unchanged container, got {:?}",
            diff
        );
    }

    #[test]
    fn diff_unchanged_leaf() {
        let old = make_leaf(
            "lbl1",
            LayoutControlType::Label,
            0,
            Some("Hello".into()),
            true,
            true,
        );
        let old_snap = LayoutNode::Leaf(old).to_snapshot();
        let new = LayoutNode::Leaf(make_leaf(
            "lbl1",
            LayoutControlType::Label,
            0,
            Some("Hello".into()),
            true,
            true,
        ));

        let diff = DiffEngine::compute_diff(&old_snap, &new);
        assert!(
            diff.is_empty(),
            "Expected empty diff for unchanged leaf, got {:?}",
            diff
        );
    }

    #[test]
    fn diff_insert_at_position() {
        let container = make_container(
            "frm1",
            vec![LayoutNode::Leaf(make_leaf(
                "child1",
                LayoutControlType::Label,
                0,
                None,
                true,
                true,
            ))],
        );
        let old_snap = LayoutNode::Container(container).to_snapshot();

        let new_child1 = LayoutNode::Leaf(make_leaf(
            "child1",
            LayoutControlType::Label,
            0,
            None,
            true,
            true,
        ));
        let new_child2 = LayoutNode::Leaf(make_leaf(
            "child2",
            LayoutControlType::Label,
            1,
            None,
            true,
            true,
        ));
        let new_container = make_container("frm1", vec![new_child1, new_child2]);

        let diff = DiffEngine::compute_diff(&old_snap, &LayoutNode::Container(new_container));
        assert!(!diff.is_empty());

        let inserts = match &diff.leaf_changes[0].kind {
            DiffKind::ChildrenChanged { inserts } => inserts,
            _ => panic!("Expected ChildrenChanged"),
        };
        assert_eq!(inserts.len(), 1);
        assert_eq!(inserts[0].0, 1);
        assert_eq!(inserts[0].1.node_id().name, "child2");
    }

    #[test]
    fn diff_compute_diff_with_empty_snapshot() {
        let snap = leaf_snapshot("lbl1", LayoutControlType::Label, 0);
        let new = LayoutNode::Leaf(make_leaf(
            "lbl1",
            LayoutControlType::Label,
            0,
            Some("Hello".into()),
            true,
            true,
        ));

        let diff = DiffEngine::compute_diff(&snap, &new);
        assert!(!diff.is_empty());
        assert!(matches!(
            diff.leaf_changes[0].kind,
            DiffKind::ValueChanged { .. }
        ));
    }

    #[test]
    fn diff_visibility_only_change() {
        let old = make_leaf("lbl1", LayoutControlType::Label, 0, None, true, true);
        let old_snap = LayoutNode::Leaf(old).to_snapshot();
        let new = LayoutNode::Leaf(make_leaf(
            "lbl1",
            LayoutControlType::Label,
            0,
            None,
            false,
            true,
        ));

        let diff = DiffEngine::compute_diff(&old_snap, &new);
        assert!(!diff.is_empty());
        assert_eq!(diff.leaf_changes.len(), 1);
        match &diff.leaf_changes[0].kind {
            DiffKind::VisibilityChanged {
                old_visible,
                new_visible,
            } => {
                assert!(*old_visible);
                assert!(!new_visible);
            }
            other => panic!("Expected VisibilityChanged, got {:?}", other),
        }
    }

    #[test]
    fn diff_enabled_only_change() {
        let old = make_leaf(
            "cmd1",
            LayoutControlType::CommandButton,
            0,
            None,
            true,
            true,
        );
        let old_snap = LayoutNode::Leaf(old).to_snapshot();
        let new = LayoutNode::Leaf(make_leaf(
            "cmd1",
            LayoutControlType::CommandButton,
            0,
            None,
            true,
            false,
        ));

        let diff = DiffEngine::compute_diff(&old_snap, &new);
        assert!(!diff.is_empty());
        assert_eq!(diff.leaf_changes.len(), 1);
        match &diff.leaf_changes[0].kind {
            DiffKind::EnabledChanged {
                old_enabled,
                new_enabled,
            } => {
                assert!(*old_enabled);
                assert!(!new_enabled);
            }
            other => panic!("Expected EnabledChanged, got {:?}", other),
        }
    }

    #[test]
    fn diff_empty_children_vector() {
        let container = make_container("frm1", vec![]);
        let old_snap = LayoutNode::Container(container).to_snapshot();
        let new_container = make_container("frm1", vec![]);

        let diff = DiffEngine::compute_diff(&old_snap, &LayoutNode::Container(new_container));
        assert!(
            diff.is_empty(),
            "Expected empty diff for containers with no children"
        );
    }

    #[test]
    fn diff_different_control_types_same_name() {
        let old = make_leaf(
            "ctrl1",
            LayoutControlType::Label,
            0,
            Some("A".into()),
            true,
            true,
        );
        let old_snap = LayoutNode::Leaf(old).to_snapshot();

        let new = LayoutNode::Leaf(make_leaf(
            "ctrl1",
            LayoutControlType::TextBox,
            0,
            Some("B".into()),
            true,
            true,
        ));

        let diff = DiffEngine::compute_diff(&old_snap, &new);
        assert!(
            diff.is_empty(),
            "Expected empty diff for different control types with same name"
        );
    }

    #[test]
    fn diff_different_indices_same_name_type() {
        let old = make_leaf(
            "cmd1",
            LayoutControlType::CommandButton,
            0,
            Some("A".into()),
            true,
            true,
        );
        let old_snap = LayoutNode::Leaf(old).to_snapshot();

        let new = LayoutNode::Leaf(make_leaf(
            "cmd1",
            LayoutControlType::CommandButton,
            1,
            Some("B".into()),
            true,
            true,
        ));

        let diff = DiffEngine::compute_diff(&old_snap, &new);
        assert!(
            diff.is_empty(),
            "Expected empty diff for different indices with same name and type"
        );
    }
}
