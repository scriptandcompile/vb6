//! Form event procedures (`Form_Load`, `Form_Unload`): the form startup
//! object runs `Form_Load` (named with the literal `Form_` prefix, not the
//! form's name), `Me` resolves to the form itself, and `dispatch_form_event`
//! supplies defaults for runtime-supplied parameters like `Cancel`.

use vb6interpret::Interpreter;
use vb6interpret::project::{LoadedProject, StartupObject};

/// The playground "Form with Load/Unload Events" example, minus the button
/// click handler.
const FORM: &str = "VERSION 5.00\n\
Begin VB.Form Form1\n\
   Caption         =   \"Form Events Test\"\n\
   ClientHeight    =   3000\n\
   ClientWidth     =   4500\n\
   Begin VB.Label lblStatus\n\
      Caption         =   \"Ready\"\n\
   End\n\
End\n\
Attribute VB_Name = \"Form1\"\n\
Private Sub Form_Load()\n\
    Debug.Print \"=== Form Loaded ===\"\n\
    lblStatus.Caption = \"Form is loaded\"\n\
End Sub\n\
Private Sub Form_Unload(Cancel As Integer)\n\
    Debug.Print \"=== Form Unloading ===\"\n\
    lblStatus.Caption = \"Form is closing\"\n\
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
        startup_object: StartupObject::Form {
            form_name: "Form1".into(),
        },
    }
}

#[test]
fn form_unload_dispatch_without_handler_is_vb_noop() {
    // Hosts wire the form close button unconditionally and dispatch
    // `Form_Unload` on it, but a form without that procedure closes quietly
    // in VB6 — no `Sub or Function not defined (Error 35)` afterwards.
    let source = FORM.replace(
        "\
Private Sub Form_Unload(Cancel As Integer)\n\
",
        "Private Sub NotUnload(Cancel As Integer)\n\
",
    );
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(&source))
        .expect("run project");
    interpreter
        .dispatch_form_event("Form_Unload", Vec::new())
        .expect("missing handler dispatches as VB6 no-op");
    interpreter
        .dispatch_form_event("Form_Unload", Vec::new())
        .expect("still no-op");
}

#[test]
fn form_load_runs_at_startup() {
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(FORM))
        .expect("run project (startup form fires Form_Load)");
    assert!(
        interpreter
            .output()
            .iter()
            .any(|line| line == "=== Form Loaded ===")
    );
    assert_eq!(
        interpreter
            .get_control_value("lblStatus", "Caption")
            .as_deref(),
        Some("Form is loaded")
    );
}

#[test]
fn me_names_the_form_itself() {
    let source = FORM.replace(
        "lblStatus.Caption = \"Form is loaded\"",
        "Debug.Print \"caption=\" & Me.Caption",
    );
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(&source))
        .expect("run project");
    assert!(
        interpreter
            .output()
            .iter()
            .any(|line| line == "caption=Form Events Test")
    );
}

#[test]
fn form_unload_event_dispatch_defaults_cancel() {
    // The event dispatch path (form close) omits runtime-supplied
    // parameters: `Cancel` defaults instead of raising "wrong number of
    // arguments".
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(FORM))
        .expect("run project");
    interpreter
        .dispatch_form_event("Form_Unload", Vec::new())
        .expect("Form_Unload dispatch");
    assert!(
        interpreter
            .output()
            .iter()
            .any(|line| line == "=== Form Unloading ===")
    );
    assert_eq!(
        interpreter
            .get_control_value("lblStatus", "Caption")
            .as_deref(),
        Some("Form is closing")
    );
}

/// Builds only the loaded form (bindings come from it, not the interpreter).
fn loaded_form(source: &str) -> vb6interpret::project::LoadedForm {
    let source_file = vb6parse::io::SourceFile::from_string("Form1.frm", source);
    let form_file = vb6parse::FormFile::parse(&source_file)
        .ok_or_errors()
        .expect("parse form file");
    vb6interpret::project::LoadedForm {
        name: "Form1".into(),
        file_name: "Form1.frm".into(),
        parsed: form_file,
        raw_bytes: source.as_bytes().to_vec(),
    }
}

#[test]
fn textbox_change_event_is_bound_and_dispatches() {
    // The playground wires control events from `LoadedForm::event_bindings`:
    // `Text1_Change` yields the pair ("Text1", "Change") — the exact event
    // name the DOM wiring maps to an `input` listener. The host syncs typed
    // text into the snapshot (`set_control_value`) before dispatching.
    let source = "VERSION 5.00\n\
Begin VB.Form Form1\n\
   Caption         =   \"Change Test\"\n\
   Begin VB.Label lblCharCount\n\
      Caption         =   \"Character count: 0\"\n\
   End\n\
   Begin VB.TextBox Text1\n\
   End\n\
End\n\
Attribute VB_Name = \"Form1\"\n\
Private Sub Text1_Change()\n\
    lblCharCount.Caption = \"Character count: \" & Len(Text1.Text)\n\
    Debug.Print \"Text changed to: \" & Text1.Text\n\
End Sub\n";

    let form = loaded_form(source);
    let bindings = form.event_bindings();
    assert_eq!(
        bindings
            .get(&("Text1".to_string(), "Change".to_string()))
            .map(String::as_str),
        Some("Text1_Change"),
        "Text1_Change binds to control `Text1`, event `Change`"
    );

    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(source))
        .expect("run project");
    assert!(
        interpreter.set_control_value("Text1", "Text", "hello"),
        "snapshot accepts Text1.Text"
    );
    interpreter
        .dispatch_form_event("Text1_Change", Vec::new())
        .expect("Text1_Change dispatch");
    assert!(
        interpreter
            .output()
            .iter()
            .any(|line| line == "Text changed to: hello")
    );
    assert!(
        interpreter
            .take_control_updates()
            .iter()
            .any(|(control, property, value)| {
                control == "lblcharcount" && property == "caption" && value == "Character count: 5"
            }),
        "Caption write drains for the label"
    );
}
