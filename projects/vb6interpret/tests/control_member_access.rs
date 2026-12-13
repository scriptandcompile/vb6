//! Form-control member access (`Text1.Text`, `cmdOK.Caption`): the
//! interpreter snapshots controls declared in a form's `Begin … End` block,
//! reads properties through member access, and writes them with `Let`.

use vb6interpret::Interpreter;
use vb6interpret::project::{LoadedProject, StartupObject};

/// A form with a TextBox and a CommandButton, a `Main` startup procedure that
/// exercises control member access, and the two event procedures.
const FORM: &str = "VERSION 5.00\n\
Begin VB.Form Form1\n\
   Caption         =   \"Simple Form\"\n\
   Begin VB.TextBox Text1\n\
      Height          =   375\n\
      Left            =   240\n\
      Text            =   \"init\"\n\
   End\n\
   Begin VB.CommandButton cmdOK\n\
      Caption         =   \"&OK\"\n\
   End\n\
End\n\
Attribute VB_Name = \"Form1\"\n\
Private Sub cmdOK_Click()\n\
    Text1.Text = \"typed\"\n\
    Debug.Print \"You entered: \" & Text1.Text\n\
End Sub\n\
Private Sub Main()\n\
    cmdOK_Click\n\
    Probe\n\
End Sub\n\
Private Sub Probe()\n\
    Debug.Print \"caption=\" & cmdOK.Caption\n\
    Debug.Print \"visible=\" & Text1.Visible\n\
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

#[test]
fn combo_list_methods_drive_listcount() {
    // The playground's "Full Controls Test" example seeds its combo from
    // `Form_Load`: `cboItems.AddItem` is a control method call, and
    // `cboItems.ListCount` reads the control's list length.
    let source = "VERSION 5.00\n\
Begin VB.Form Form1\n\
   Caption         =   \"Combo Test\"\n\
   Begin VB.ComboBox cboItems\n\
      Left            =   240\n\
   End\n\
End\n\
Attribute VB_Name = \"Form1\"\n\
Private Sub Main()\n\
    cboItems.AddItem \"Item 1\"\n\
    cboItems.AddItem \"Item 2\"\n\
    Debug.Print \"count=\" & cboItems.ListCount\n\
    cboItems.Clear\n\
    cboItems.AddItem \"Item 3\"\n\
    Debug.Print \"after=\" & cboItems.ListCount\n\
End Sub\n";
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(source))
        .expect("run project");
    assert_eq!(
        interpreter.output(),
        ["count=2".to_string(), "after=1".to_string()]
    );
    // The host UI re-renders the option list from the drained updates: a
    // dirty control's entry is its *final* whole list, joined with newlines.
    let updates = interpreter.take_control_updates();
    assert!(
        updates.contains(&(
            "cboitems".to_string(),
            "list".to_string(),
            "Item 3".to_string()
        )),
        "updates: {updates:?}"
    );
}

#[test]
fn control_method_call_on_wrong_kind_reports_438() {
    // `cmdOK.AddItem` is a name lookup miss on the control name *and* an
    // unsupported method: error 438 (not 35), naming the control.
    let source = "VERSION 5.00\n\
Begin VB.Form Form1\n\
   Caption         =   \"Wrong Kind\"\n\
   Begin VB.CommandButton cmdOK\n\
      Caption         =   \"&OK\"\n\
   End\n\
End\n\
Attribute VB_Name = \"Form1\"\n\
Private Sub Main()\n\
    cmdOK.AddItem \"x\"\n\
End Sub\n";
    let mut interpreter = Interpreter::new();
    let error = interpreter
        .run_project(&project(source))
        .expect_err("AddItem is not a CommandButton method");
    assert_eq!(error.error.number, 438);
    assert!(
        error.error.description.contains("CommandButton 'cmdOK'"),
        "description: {}",
        error.error.description
    );
}

#[test]
fn checkbox_value_uses_vb_checked_numerics() {
    // `CheckBox.Value` in VB6 is `vbUnchecked = 0`/`vbChecked = 1`/
    // `vbGrayed = 2`, and the "Full Controls Test" form compares it with
    // `= 1`. A `True`/`False` string silently makes every comparison false:
    // seeding must speak the numerics.
    let source = "VERSION 5.00\n\
Begin VB.Form Form1\n\
   Caption         =   \"Check Test\"\n\
   Begin VB.CheckBox chkOption1\n\
      Caption         =   \"Option 1\"\n\
   End\n\
End\n\
Attribute VB_Name = \"Form1\"\n\
Private Sub Main()\n\
    Debug.Print \"state=\" & IIf(chkOption1.Value = 1, \"On\", \"Off\")\n\
End Sub\n";
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(source))
        .expect("run project");
    assert_eq!(
        interpreter
            .get_control_value("chkOption1", "Value")
            .as_deref(),
        Some("0"),
        "unchecked CheckBox seeds as vbUnchecked"
    );
    assert_eq!(interpreter.output(), ["state=Off".to_string()]);
    assert!(
        interpreter.set_control_value("chkOption1", "Value", "1"),
        "host value sync"
    );
    interpreter
        .dispatch_form_event("Main", Vec::new())
        .expect("Main rerun");
    assert_eq!(
        interpreter.output(),
        ["state=Off".to_string(), "state=On".to_string()],
        "checked CheckBox.Value compares true against 1"
    );
}

#[test]
fn nested_frame_controls_are_seeded() {
    // A control inside `Begin VB.Frame` is addressed by its bare name in
    // code: seeding must recurse into container controls. Missing from the
    // snapshot, its member access fell through to bare-identifier eval as
    // "Unsupported expression node: Identifier" (error 5).
    let source = "VERSION 5.00\n\
Begin VB.Form Form1\n\
   Caption         =   \"Frame Nesting\"\n\
   Begin VB.Frame Frame1\n\
      Caption         =   \"Options\"\n\
      Begin VB.CheckBox chkOption1\n\
         Caption         =   \"Enable Option 1\"\n\
      End\n\
   End\n\
End\n\
Attribute VB_Name = \"Form1\"\n\
Private Sub Main()\n\
    chkOption1.Caption = \"Renamed\"\n\
    Debug.Print \"caption=\" & chkOption1.Caption\n\
End Sub\n";
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(source))
        .expect("run project");
    assert_eq!(interpreter.output(), ["caption=Renamed".to_string()]);
}

#[test]
fn control_member_let_and_read_roundtrip() {
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(FORM))
        .expect("run project (Main calls the event procedures)");
    assert_eq!(
        interpreter.output(),
        &[
            "You entered: typed".to_string(),
            "caption=&OK".to_string(),
            "visible=True".to_string(),
        ]
    );
}

#[test]
fn control_value_sync_updates_the_snapshot() {
    // The playground DOM sync path (`set_control_value`) feeds values into
    // the same snapshot member access reads from.
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(FORM))
        .expect("run project");
    assert!(interpreter.set_control_value("Text1", "Text", "from DOM"));
    assert_eq!(
        interpreter.get_control_value("Text1", "Text").as_deref(),
        Some("from DOM")
    );
}

#[test]
fn caption_writes_are_drained_for_the_ui() {
    // The playground patches its rendered form from `take_control_updates`:
    // property writes (`cmdOK.Caption = "clicked"`) made during an event
    // procedure must surface exactly once, then the set stays drained.
    let source = FORM.replace(
        "Text1.Text = \"typed\"",
        "cmdOK.Caption = \"clicked\"\n Text1.Text = \"typed\"",
    );
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(&source))
        .expect("run project");
    let updates = interpreter.take_control_updates();
    assert!(
        updates.contains(&("cmdok".into(), "caption".into(), "clicked".into())),
        "updates: {updates:?}"
    );
    // `Value` is a TextBox alias of `Text`: it must not be emitted alongside
    // it (either order would clobber the other's value on the host side).
    assert!(
        updates
            .iter()
            .all(|(control, property, _)| !(control == "text1" && property == "value")),
        "updates: {updates:?}"
    );
    assert!(interpreter.take_control_updates().is_empty());
}

#[test]
fn unknown_control_property_reports_error() {
    let source = FORM.replace(
        "Debug.Print \"visible=\" & Text1.Visible",
        "    Debug.Print Text1.Frobnicate",
    );
    let mut interpreter = Interpreter::new();
    let error = interpreter
        .run_project(&project(&source))
        .expect_err("Text1.Frobnicate must raise");
    assert_eq!(error.error.number, 438);
    assert!(error.error.description.contains("Frobnicate"));
}
