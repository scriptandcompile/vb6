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
