use vb6interpret::Interpreter;
use vb6interpret::project::{LoadedProject, StartupObject};

/// `run_project` merges a form's procedures with their line numbers shifted
/// past the lines the file CST omits (`line_offset`), so runtime errors
/// inside a form procedure report the absolute source line.
///
/// The playground runs `cmdOK_Click` via `call_sub` on a button click; a
/// runtime error there used to be reported at the CST-relative line 2
/// (`cmdOK_Click` is the first CST child) instead of the `Debug.Print` line.
#[test]
fn form_procedure_error_reports_absolute_line() {
    let source = "VERSION 5.00\n\
Begin VB.Form Form1\n\
   Caption         =   \"Simple Form\"\n\
   Begin VB.CommandButton cmdOK\n\
      Caption         =   \"&OK\"\n\
   End\n\
End\n\
Attribute VB_Name = \"Form1\"\n\
Private Sub cmdOK_Click()\n\
    Debug.Print \"You entered: \" & Text1.Text\n\
End Sub\n";
    // The failing statement must stay on line 10 for the assertion below.
    let debug_print_line = source
        .split('\n')
        .nth(9)
        .expect("line 10 exists")
        .trim_start();
    assert!(debug_print_line.starts_with("Debug.Print"));

    let source_file = vb6parse::io::SourceFile::from_string("Form1.frm", source);
    let form_file = vb6parse::FormFile::parse(&source_file)
        .ok_or_errors()
        .expect("parse form file");

    let project = LoadedProject {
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
            sub_name: "cmdOK_Click".into(),
        },
    };

    let mut interp = Interpreter::new();
    let error = interp
        .run_project(&project)
        .expect_err("Text1.Text must fail at runtime");
    assert_eq!(error.line, Some(10));
    assert_eq!(error.procedure.as_deref(), Some("cmdOK_Click"));
}
