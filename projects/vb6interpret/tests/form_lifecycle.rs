//! Host-driven form lifecycle: `hide_form` and `unload_form` flip the
//! form's `Visible` snapshot (VB6 `FormX.Hide`), and unloading runs the
//! form's `Form_Unload` handler first (VB6 `Unload FormX`).

use vb6interpret::Interpreter;
use vb6interpret::project::{LoadedProject, StartupObject};

/// A form with load/unload handlers, plus procedures exercising the in-code
/// hide (`Form1.Hide` flips the `Me` copy, so `Me.Visible` follows).
const FORM: &str = "VERSION 5.00\n\
Begin VB.Form Form1\n\
   Caption         =   \"Form Lifecycle Test\"\n\
   ClientHeight    =   3000\n\
   ClientWidth     =   4500\n\
End\n\
Attribute VB_Name = \"Form1\"\n\
Private Sub Form_Load()\n\
End Sub\n\
Private Sub Form_Unload(Cancel As Integer)\n\
    Debug.Print \"unloading\"\n\
End Sub\n\
Private Sub PrintVisible()\n\
    Debug.Print Me.Visible\n\
End Sub\n\
Private Sub DoHide()\n\
    Form1.Hide\n\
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
fn hide_marks_the_form_invisible_through_the_updates() {
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(FORM))
        .expect("run project");

    assert!(
        interpreter.hide_form("Form1"),
        "the loaded form addresses by name"
    );
    let updates = interpreter.take_control_updates();
    assert!(
        updates
            .iter()
            .any(|(control, property, value)| control == "me"
                && property == "visible"
                && value == "False"),
        "the host hides the form itself: {updates:?}"
    );

    // A name that is not a loaded form is not a hide.
    assert!(!interpreter.hide_form("Form2"));
}

#[test]
fn unload_runs_the_handler_then_retires_the_form() {
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(FORM))
        .expect("run project");

    assert!(
        matches!(interpreter.unload_form("Form1"), Ok(true)),
        "the startup form unloads"
    );
    assert!(
        interpreter.output_text().contains("unloading"),
        "`Form_Unload` runs before the form hides"
    );

    let updates = interpreter.take_control_updates();
    assert!(
        updates
            .iter()
            .any(|(control, property, value)| control == "me"
                && property == "visible"
                && value == "False"),
        "the unloaded form is hidden: {updates:?}"
    );

    assert!(
        matches!(interpreter.unload_form("Form1"), Ok(false)),
        "the unloaded form no longer addresses a loaded form"
    );
    assert!(!interpreter.hide_form("Form1"));
}

#[test]
fn unload_without_handler_is_a_vb_noop_and_still_hides() {
    let source = FORM.replace("Form_Unload", "NotUnload");
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(&source))
        .expect("run project");

    assert!(
        matches!(interpreter.unload_form("Form1"), Ok(true)),
        "a form without a `Form_Unload` procedure unloads quietly"
    );
    assert!(!interpreter.output_text().contains("unloading"));
    let updates = interpreter.take_control_updates();
    assert!(
        updates
            .iter()
            .any(|(control, property, value)| control == "me"
                && property == "visible"
                && value == "False"),
        "the missing handler still hides the form: {updates:?}"
    );
}

#[test]
fn form_hide_in_code_flips_me_visible() {
    let mut interpreter = Interpreter::new();
    interpreter
        .run_project(&project(FORM))
        .expect("run project");

    interpreter
        .dispatch_form_event("PrintVisible", Vec::new())
        .expect("visible before the hide");
    interpreter
        .dispatch_form_event("DoHide", Vec::new())
        .expect("Form1.Hide dispatches");
    interpreter
        .dispatch_form_event("PrintVisible", Vec::new())
        .expect("visible after the hide");

    let output = interpreter.output_text();
    assert!(output.contains("True"), "visible at load: {output}");
    assert!(
        output.contains("False"),
        "`Form1.Hide` flips `Me.Visible`: {output}"
    );
}
