//! Tier 2 — CSS property diff.
//!
//! Extracts every element's inline style declarations from rendered HTML,
//! keyed by a logical control path (`Label1`, `Frame1>PictureBox1`, ...),
//! and diffs the two maps by property. This turns a Tier 1 line diff into a
//! precise `control:property | expected | actual` table pinpointing twip
//! conversion errors, color mismatches and font sizing bugs.

use super::compare::{Node, parse_fragment, style_map};
use std::collections::{BTreeMap, BTreeSet};

/// One property-level change on one control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssChange {
    /// Logical control path (`Label1`, `Frame1>PictureBox1`, ...).
    pub control: String,
    /// CSS property name, lower-cased.
    pub property: String,
    /// Golden value, `None` when the property appears only in the actual.
    pub expected: Option<String>,
    /// Captured value, `None` when the property appears only in the golden.
    pub actual: Option<String>,
}

impl CssChange {
    /// Renders a side of the change, or the absent marker.
    fn absent_marker(side: &Option<String>) -> &str {
        side.as_deref().unwrap_or("(absent)")
    }
}

/// control path -> (property -> value), for every styled element.
pub type StyleTree = BTreeMap<String, BTreeMap<String, String>>;

/// Extract the style tree of a rendered HTML fragment.
pub fn extract(html: &str) -> StyleTree {
    let nodes = parse_fragment(html);
    let mut tree = StyleTree::new();
    walk(&nodes, "", &mut tree);
    tree
}

/// Property-level diff between golden HTML and actual HTML.
pub fn diff(expected_html: &str, actual_html: &str) -> Vec<CssChange> {
    let expected = extract(expected_html);
    let actual = extract(actual_html);
    let mut changes = Vec::new();
    for (control, expected_props) in &expected {
        let actual_props = actual.get(control).cloned().unwrap_or_default();
        let properties: BTreeSet<&String> =
            expected_props.keys().chain(actual_props.keys()).collect();
        for property in properties {
            let (e, a) = (expected_props.get(property), actual_props.get(property));
            if e != a {
                changes.push(CssChange {
                    control: control.clone(),
                    property: property.clone(),
                    expected: e.cloned(),
                    actual: a.cloned(),
                });
            }
        }
    }
    // Controls only in the actual output: everything they carry is new.
    for control in actual.keys().filter(|c| !expected.contains_key(c.as_str())) {
        let actual_props = &actual[control];
        for (property, value) in actual_props {
            changes.push(CssChange {
                control: control.clone(),
                property: property.clone(),
                expected: None,
                actual: Some(value.clone()),
            });
        }
    }
    changes
}

/// One report line per change: `control:property: expected -> actual`.
pub fn render(changes: &[CssChange]) -> String {
    changes
        .iter()
        .map(|change| {
            format!(
                "  {}:{}: {} -> {}",
                change.control,
                change.property,
                CssChange::absent_marker(&change.expected),
                CssChange::absent_marker(&change.actual)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn walk(nodes: &[Node], prefix: &str, tree: &mut StyleTree) {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for node in nodes {
        let Node::Element {
            name,
            attrs,
            children,
        } = node
        else {
            continue;
        };
        // VB elements identify themselves with an id or vb6-<kind> class;
        // anonymous wrappers fall back to the tag name.
        let base = attrs
            .iter()
            .find(|(key, _)| key == "id" || key == "class")
            .and_then(|(_, value)| value.split_whitespace().next())
            .filter(|value| !value.is_empty())
            .map_or_else(|| name.clone(), String::from);
        let label = match counts.get_mut(&base) {
            // Disambiguate siblings with the same label (e.g. two inputs).
            Some(count) => {
                *count += 1;
                format!("{base}#{count}")
            }
            None => {
                counts.insert(base.clone(), 0);
                base
            }
        };
        let path = if prefix.is_empty() {
            label
        } else {
            format!("{prefix}>{label}")
        };
        let props = attrs
            .iter()
            .find(|(key, _)| key == "style")
            .map_or_else(BTreeMap::new, |(_, style)| style_map(style));
        tree.insert(path.clone(), props);
        walk(children, &path, tree);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_per_control_styles() {
        let tree = extract(
            r#"<div class="vb6-form" style="width:100px"><input id="Text1" type="text" style="left: 33.3px;  top:80.0px"></div>"#,
        );
        assert!(tree.contains_key("vb6-form"));
        // The nested input is keyed by its full control path.
        let input = tree
            .iter()
            .find(|(control, _)| control.ends_with("Text1"))
            .expect("Text1 extracted");
        assert_eq!(input.1["left"], "33.3px");
        assert_eq!(input.1["top"], "80.0px");
    }

    #[test]
    fn reports_property_level_changes() {
        let changes = diff(
            r#"<div id="Label1" style="font-size:11px; color:red">x</div>"#,
            r#"<div id="Label1" style="font-size:12px; background:red">x</div>"#,
        );
        let rendered = render(&changes);
        assert!(rendered.contains("Label1:font-size: 11px -> 12px"));
        assert!(rendered.contains("Label1:color: red -> (absent)"));
        assert!(rendered.contains("Label1:background: (absent) -> red"));
        assert_eq!(changes.len(), 3);
    }

    #[test]
    fn control_present_in_only_one_side_is_reported() {
        let changes = diff(
            r#"<div id="Label1" style="color:red">x</div><div id="Ghost1" style="color:blue">y</div>"#,
            r#"<div id="Label1" style="color:red">x</div>"#,
        );
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].control, "Ghost1");
        assert_eq!(changes[0].property, "color");
        assert_eq!(changes[0].expected.as_deref(), Some("blue"));
        assert_eq!(changes[0].actual, None);
    }
}
