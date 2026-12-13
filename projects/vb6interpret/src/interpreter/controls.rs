//! Form-control state for member access (`Text1.Text`).
//!
//! The interpreter keeps a snapshot of each control declared in the form
//! file's `Begin VB.ControlType Name … End` block. The snapshot seeds the
//! control's initial property values; member reads and Let-assignments
//! ([`Interpreter::control_property`] / [`Interpreter::set_control_property`])
//! read and update this snapshot.

use std::collections::HashMap;

use vb6parse::language::{Activation, Control, ControlKind, Visibility};
use vb6runtime::VBVariant;

/// The live state of one form control: its VB6 type name plus the current
/// value of every interpreter-writable property. Keys are lowercased.
#[derive(Debug)]
pub(crate) struct ControlState {
    pub(crate) type_name: &'static str,
    pub(crate) props: HashMap<String, VBVariant>,
    /// Items in the control's list, for the list methods `ComboBox` and
    /// `ListBox` support (`AddItem` appends, `Clear` empties, and
    /// `ListCount` counts them).
    pub(crate) list: Vec<VBVariant>,
}

/// Build the initial snapshot of a form's own interpreter-writable
/// properties (`Me.Caption`, ...), addressable under the `Me` key.
pub(crate) fn form_state(form: &vb6parse::language::Form) -> ControlState {
    let properties = &form.properties;
    let mut props = HashMap::new();
    macro_rules! insert {
        ($name:expr, $value:expr) => {
            props.insert($name.to_lowercase().to_string(), $value);
        };
    }

    insert!("Caption", VBVariant::String(properties.caption.clone()));
    insert!("Height", VBVariant::Long(properties.height));
    insert!("Width", VBVariant::Long(properties.width));
    insert!("Left", VBVariant::Long(properties.left));
    insert!("Top", VBVariant::Long(properties.top));
    insert!("ClientHeight", VBVariant::Long(properties.client_height));
    insert!("ClientWidth", VBVariant::Long(properties.client_width));
    insert!(
        "Enabled",
        VBVariant::Boolean(properties.enabled == Activation::Enabled)
    );
    insert!(
        "Visible",
        VBVariant::Boolean(properties.visible == Visibility::Visible)
    );

    ControlState {
        type_name: "Form",
        props,
        list: Vec::new(),
    }
}

/// Build the initial control snapshot from a parsed `Begin … End` block.
pub(crate) fn control_state(control: &Control) -> ControlState {
    let mut props = HashMap::new();
    macro_rules! insert {
        ($name:expr, $value:expr) => {
            props.insert($name.to_lowercase().to_string(), $value);
        };
    }

    // Metadata carried by every control.
    insert!("Index", VBVariant::Long(control.index()));
    insert!("Tag", VBVariant::String(control.tag().to_string()));

    let type_name = match &control.kind() {
        ControlKind::TextBox { properties } => {
            insert!("Text", VBVariant::String(properties.text.clone()));
            insert!("Value", VBVariant::String(properties.text.clone()));
            insert!("MaxLength", VBVariant::Long(properties.max_length));
            insert!("Locked", VBVariant::Boolean(properties.locked));
            insert!("TabIndex", VBVariant::Long(properties.tab_index));
            insert!(
                "Enabled",
                VBVariant::Boolean(properties.enabled == Activation::Enabled)
            );
            insert!(
                "Visible",
                VBVariant::Boolean(properties.visible == Visibility::Visible)
            );
            insert!("Left", VBVariant::Long(properties.left));
            insert!("Top", VBVariant::Long(properties.top));
            insert!("Width", VBVariant::Long(properties.width));
            insert!("Height", VBVariant::Long(properties.height));
            "TextBox"
        }
        ControlKind::CommandButton { properties } => {
            insert!("Caption", VBVariant::String(properties.caption.clone()));
            insert!(
                "Enabled",
                VBVariant::Boolean(properties.enabled == Activation::Enabled)
            );
            insert!("TabIndex", VBVariant::Long(properties.tab_index));
            insert!("Left", VBVariant::Long(properties.left));
            insert!("Top", VBVariant::Long(properties.top));
            insert!("Width", VBVariant::Long(properties.width));
            insert!("Height", VBVariant::Long(properties.height));
            "CommandButton"
        }
        ControlKind::Label { properties } => {
            insert!("Caption", VBVariant::String(properties.caption.clone()));
            insert!(
                "Visible",
                VBVariant::Boolean(properties.visible == Visibility::Visible)
            );
            insert!(
                "Enabled",
                VBVariant::Boolean(properties.enabled == Activation::Enabled)
            );
            insert!("Left", VBVariant::Long(properties.left));
            insert!("Top", VBVariant::Long(properties.top));
            insert!("Width", VBVariant::Long(properties.width));
            insert!("Height", VBVariant::Long(properties.height));
            "Label"
        }
        ControlKind::CheckBox { properties } => {
            insert!("Caption", VBVariant::String(properties.caption.clone()));
            // VB6 exposes `CheckBox.Value` as `vbUnchecked = 0`,
            // `vbChecked = 1`, `vbGrayed = 2` — code like
            // `If chkOption1.Value = 1 Then` depends on those numerics,
            // not on `True`/`False` strings.
            let value = match properties.value {
                vb6parse::language::CheckBoxValue::Checked => "1",
                vb6parse::language::CheckBoxValue::Grayed => "2",
                vb6parse::language::CheckBoxValue::Unchecked => "0",
            };
            insert!("Value", VBVariant::String(value.to_string()));
            "CheckBox"
        }
        ControlKind::OptionButton { properties } => {
            insert!("Caption", VBVariant::String(properties.caption.clone()));
            let value = if properties.value == vb6parse::language::OptionButtonValue::Selected {
                "True"
            } else {
                "False"
            };
            insert!("Value", VBVariant::String(value.to_string()));
            "OptionButton"
        }
        ControlKind::Frame { properties, .. } => {
            insert!("Caption", VBVariant::String(properties.caption.clone()));
            "Frame"
        }
        ControlKind::ComboBox { properties } => {
            insert!("Text", VBVariant::String(properties.text.clone()));
            "ComboBox"
        }
        ControlKind::Timer { properties } => {
            insert!("Interval", VBVariant::Long(properties.interval));
            "Timer"
        }
        ControlKind::PictureBox { .. } => "PictureBox",
        ControlKind::Image { .. } => "Image",
        ControlKind::ListBox { .. } => "ListBox",
        _ => "Control",
    };

    ControlState {
        type_name,
        props,
        list: Vec::new(),
    }
}
