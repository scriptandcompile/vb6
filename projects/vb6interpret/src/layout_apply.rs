//! Reflecting interpreter control-property writes onto the layout model.
//!
//! Hosts that render forms from [`vb6runtime`]'s layout model (Tauri, and
//! anything re-rendering with [`vb6runtime::layout::render`]) only see the
//! values baked into the model when the form was loaded. Program writes to
//! control properties (`lblStatus.Caption = "Ready"`, made from `Form_Load`
//! or an event procedure) land in the interpreter's control snapshot, so
//! they must be replayed onto the model for the next render to show them.
//!
//! [`Interpreter::take_control_updates`] drains the pending writes;
//! [`apply_control_updates`] replays them onto the loaded layout form.

use vb6runtime::layout::model::{LayoutLeaf, LayoutNode};
use vb6runtime::layout::{self};

/// Applies drained `(control, property, value)` triples to the layout form
/// loaded under `form_handle`. Names and properties are matched
/// case-insensitively; a `Me` update targets the form itself
/// (`Caption`, `Visible`, `Enabled`).
pub fn apply_control_updates(form_handle: u32, updates: &[(String, String, String)]) {
    let _ = layout::get_form_mut(form_handle, |form| {
        for (control, property, value) in updates {
            if control == "me" {
                match property.as_str() {
                    "caption" => form.caption = value.clone(),
                    "visible" => form.visible = parse_bool(value),
                    "enabled" => form.enabled = parse_bool(value),
                    _ => {}
                }
                continue;
            }
            apply_to_node(&mut form.root_node, control, property, value);
        }
    });
}

/// Walks the node tree looking for a control with this name, and writes
/// `property` onto it when the kind supports it.
fn apply_to_node(node: &mut LayoutNode, control: &str, property: &str, value: &str) {
    match node {
        LayoutNode::Container(container) => {
            if container.name.eq_ignore_ascii_case(control) {
                match property {
                    "caption" => container.caption = Some(value.to_string()),
                    "visible" => container.visible = parse_bool(value),
                    "enabled" => container.enabled = parse_bool(value),
                    _ => {}
                }
            }
            for child in &mut container.children {
                apply_to_node(child, control, property, value);
            }
        }
        LayoutNode::Leaf(leaf) if leaf.name().eq_ignore_ascii_case(control) => {
            apply_to_leaf(leaf, property, value);
        }
        LayoutNode::Leaf(_) => {}
    }
}

/// Writes `property` onto a matched leaf. Unknown (kind, property) pairs,
/// such as `Caption` on a shape control, are ignored.
fn apply_to_leaf(leaf: &mut LayoutLeaf, property: &str, value: &str) {
    match property {
        "visible" => leaf.set_visible(parse_bool(value)),
        "enabled" => leaf.set_enabled(parse_bool(value)),
        _ => match leaf {
            LayoutLeaf::Label(l) if property == "caption" => l.caption = value.to_string(),
            LayoutLeaf::CommandButton(b) if property == "caption" => b.caption = value.to_string(),
            LayoutLeaf::CheckBox(c) if property == "caption" => c.caption = Some(value.to_string()),
            // The snapshot speaks `CheckBox.Value` numerics
            // (`vbUnchecked`/`vbChecked`/`vbGrayed` = 0/1/2); the model and
            // its renderer use `"False"`/`"True"`/`"Grayed"`.
            LayoutLeaf::CheckBox(c) if property == "value" => {
                c.checked = match value {
                    "1" | "True" => "True",
                    "2" | "Grayed" => "Grayed",
                    _ => "False",
                }
                .to_string();
            }
            LayoutLeaf::OptionButton(c) if property == "caption" => {
                c.caption = Some(value.to_string())
            }
            LayoutLeaf::TextBox(t) if matches!(property, "text" | "value") => {
                t.value = value.to_string()
            }
            LayoutLeaf::ComboBox(c) if property == "list" => c.items = split_list(value),
            LayoutLeaf::ListBox(l) if property == "list" => l.items = split_list(value),
            _ => {}
        },
    }
}

/// The drained list contents (`AddItem`/`Clear`) arrive newline-joined; an
/// empty string is an empty list.
fn split_list(value: &str) -> Vec<String> {
    if value.is_empty() {
        Vec::new()
    } else {
        value.split('\n').map(str::to_string).collect()
    }
}

/// The interpreter stringifies booleans as `"True"`/`"False"`.
fn parse_bool(value: &str) -> bool {
    value.eq_ignore_ascii_case("true")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_bool_accepts_interpreter_strings() {
        assert!(parse_bool("True"));
        assert!(parse_bool("true"));
        assert!(!parse_bool("False"));
    }
}
