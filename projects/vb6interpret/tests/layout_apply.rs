//! Replay of interpreter control-property writes onto the layout model
//! ([`vb6interpret::layout_apply`]): the Tauri host re-renders from the model,
//! so a caption/text write must land on the model's nodes for `update_form`
//! to show it.

use vb6interpret::Interpreter;
use vb6interpret::project::{LoadedProject, StartupObject};
use vb6runtime::layout::{self, LayoutConfig};

/// A form whose startup procedure writes a button caption and a textbox text.
const FORM: &str = "VERSION 5.00\n\
Begin VB.Form Form1\n\
   Caption         =   \"Apply Test\"\n\
   Begin VB.CommandButton cmdOK\n\
      Caption         =   \"&OK\"\n\
   End\n\
   Begin VB.TextBox Text1\n\
      Text            =   \"init\"\n\
   End\n\
    Begin VB.ComboBox cboList\n\
      Text            =   \"pick\"\n\
    End\n\
    Begin VB.CheckBox chkFlag\n\
      Caption         =   \"flag\"\n\
    End\n\
End\n\
Attribute VB_Name = \"Form1\"\n\
Private Sub Main()\n\
    cmdOK.Caption = \"clicked\"\n\
    Text1.Text = \"typed\"\n\
    cboList.AddItem \"Added\"\n\
    chkFlag.Value = 1\n\
End Sub\n";

fn project(source: &str) -> LoadedProject {
    let source_file = vb6parse::io::SourceFile::from_string("Form1.frm", source);
    let form_file = vb6parse::FormFile::parse(&source_file)
        .ok_or_errors()
        .expect("parse form file");
    LoadedProject {
        project_type: vb6parse::files::project::properties::CompileTargetType::Exe,
        project_name: String::new(),
        forms: vec![vb6interpret::project::LoadedForm {
            name: "Form1".into(),
            file_name: "Form1.frm".into(),
            parsed: form_file,
            raw_bytes: source.as_bytes().to_vec(),
        }],
        modules: Vec::new(),
        classes: Vec::new(),
        file_entries: Vec::new(),
        startup_object: StartupObject::SubMain {
            module_name: String::new(),
            sub_name: "Main".into(),
        },
    }
}

/// Reads a leaf's `caption` (Label/CommandButton) or `value` (TextBox) from
/// the layout model by control name.
fn leaf_text(form_handle: u32, control: &str) -> Option<String> {
    fn find(node: &vb6runtime::layout::model::LayoutNode, control: &str) -> Option<String> {
        use vb6runtime::layout::model::{LayoutLeaf, LayoutNode};
        if let LayoutNode::Leaf(leaf) = node
            && leaf.name().eq_ignore_ascii_case(control)
        {
            return match leaf {
                LayoutLeaf::Label(l) => Some(l.caption.clone()),
                LayoutLeaf::CommandButton(b) => Some(b.caption.clone()),
                LayoutLeaf::TextBox(t) => Some(t.value.clone()),
                _ => None,
            };
        }
        node.children().iter().find_map(|c| find(c, control))
    }
    layout::get_form(form_handle, |form| find(&form.root_node, control)).flatten()
}

/// Reads a CheckBox leaf's `checked` state from the layout model by control
/// name.
fn checked_state(form_handle: u32, control: &str) -> Option<String> {
    use vb6runtime::layout::model::{LayoutLeaf, LayoutNode};
    fn find(node: &LayoutNode, control: &str) -> Option<String> {
        if let LayoutNode::Leaf(leaf) = node
            && leaf.name().eq_ignore_ascii_case(control)
        {
            if let LayoutLeaf::CheckBox(c) = leaf {
                return Some(c.checked.clone());
            }
            return None;
        }
        node.children().iter().find_map(|c| find(c, control))
    }
    layout::get_form(form_handle, |form| find(&form.root_node, control)).flatten()
}

/// Reads a ComboBox leaf's `items` from the layout model by control name.
fn combo_items(form_handle: u32, control: &str) -> Option<Vec<String>> {
    use vb6runtime::layout::model::{LayoutLeaf, LayoutNode};
    fn find(node: &LayoutNode, control: &str) -> Option<Vec<String>> {
        if let LayoutNode::Leaf(leaf) = node
            && leaf.name().eq_ignore_ascii_case(control)
        {
            if let LayoutLeaf::ComboBox(c) = leaf {
                return Some(c.items.clone());
            }
            return None;
        }
        node.children().iter().find_map(|c| find(c, control))
    }
    layout::get_form(form_handle, |form| find(&form.root_node, control)).flatten()
}

#[test]
fn caption_writes_land_on_the_layout_model() {
    // 1. The interpreter runs the writes;
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(FORM))
        .expect("run project");
    // 2. They are drained and replayed onto the layout model;
    let handle = {
        let source_file = vb6parse::io::SourceFile::from_string("Form1.frm", FORM);
        let form_file = vb6parse::FormFile::parse(&source_file)
            .ok_or_errors()
            .expect("parse form file");
        layout::load_form(&form_file.form, vec![], &LayoutConfig::default())
    };
    let updates = interpreter.take_control_updates();
    assert!(!updates.is_empty(), "Main wrote control properties");
    vb6interpret::layout_apply::apply_control_updates(handle, &updates);
    // 3. and the model now renders the new values.
    assert_eq!(leaf_text(handle, "cmdOK").as_deref(), Some("clicked"));
    assert_eq!(leaf_text(handle, "Text1").as_deref(), Some("typed"));
    assert_eq!(
        combo_items(handle, "cboList"),
        Some(vec!["Added".to_string()]),
        "AddItem must land on the model's ComboBox items"
    );
    assert_eq!(
        checked_state(handle, "chkFlag"),
        Some("True".to_string()),
        "the numeric `Value` write must replay as the model's checked string"
    );
}
