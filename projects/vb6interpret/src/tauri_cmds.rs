//! Tauri command handlers for form rendering and engine management.
//!
//! These commands are available when the `tauri` feature is enabled.
//! They wire the VB6 form parser, layout engine, Tauri renderer, and
//! the background [`TauriEngine`][crate::TauriEngine] into Tauri IPC
//! entry points.
//!
//! # Engine Store
//!
//! The [`ENGINE_STORE`] is a process-global map of engine handles to
//! [`TauriEngine`] instances. Handles are incrementing u32 values
//! assigned on each call to `spawn_engine`. Tauri commands receive a
//! handle, look up the engine, and dispatch operations.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

use tauri::command;
use vb6parse::io::SourceFile;
use vb6runtime::VBVariant;
use vb6runtime::layout::{self, LayoutConfig};

use crate::project::LoadedForm;
use crate::tauri_engine::TauriEngine;

/// Handle type for referencing a spawned engine in the store.
///
/// Handles are incrementing u32 values starting from 0.
/// They remain valid for the lifetime of the process.
pub type EngineHandle = u32;

/// The global engine store.
///
/// Initialized lazily on first use to avoid unnecessary static allocation.
static ENGINE_STORE: LazyLock<Mutex<HashMap<EngineHandle, TauriEngine>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Next engine handle to assign.
static NEXT_ENGINE_HANDLE: LazyLock<Mutex<EngineHandle>> = LazyLock::new(|| Mutex::new(0));

// ---------------------------------------------------------------------------
// Engine management helpers (used by Tauri commands)
// ---------------------------------------------------------------------------

/// Spawn a new [`TauriEngine`] for the given project and store it in the
/// global engine store.
///
/// Returns the handle assigned to the new engine.
pub fn spawn_engine(project: crate::project::LoadedProject) -> EngineHandle {
    let (engine, _resp_rx) = TauriEngine::spawn(project);
    let mut handle = NEXT_ENGINE_HANDLE.lock().unwrap();
    let current = *handle;
    *handle += 1;
    drop(handle);

    ENGINE_STORE.lock().unwrap().insert(current, engine);
    current
}

/// Retrieve a clone of the engine from the store by handle.
pub(crate) fn get_engine(handle: EngineHandle) -> Option<TauriEngine> {
    ENGINE_STORE.lock().unwrap().get(&handle).cloned()
}

/// Remove an engine from the store by handle, stopping it first.
pub(crate) fn remove_engine(handle: EngineHandle) -> Option<TauriEngine> {
    ENGINE_STORE.lock().unwrap().remove(&handle)
}

// ---------------------------------------------------------------------------
// Tauri IPC commands
// ---------------------------------------------------------------------------

/// Tauri command: load a VB6 form from raw bytes.
///
/// Parses the form file data, converts it into the layout model,
/// and returns a [`FormHandle`][vb6runtime::layout::FormHandle] that can
/// be used to update the rendered output.
///
/// The form bytes are decoded using Windows-1252 encoding (with
/// replacement for invalid characters) to match VB6's native encoding.
#[command]
pub fn load_form(form_data: Vec<u8>) -> u32 {
    let source_file =
        SourceFile::decode_with_replacement("form.frm", &form_data).expect("failed to decode form");
    let form_file = vb6parse::FormFile::parse(&source_file).unwrap_or_fail();

    // Compute event bindings from the form
    let loaded_form = LoadedForm {
        name: form_file.attributes.name.clone(),
        file_name: "form.frm".to_string(),
        parsed: form_file.clone(),
        raw_bytes: form_data,
    };
    let bindings = loaded_form.event_bindings();
    let event_procedures: Vec<_> = bindings
        .into_iter()
        .map(|((control, event), procedure)| (control, event, procedure))
        .collect();

    layout::load_form(&form_file.form, event_procedures, &LayoutConfig::default())
}

/// Tauri command: render a form to an HTML fragment string.
///
/// Uses the [`TauriRenderer`][vb6runtime::layout::renderer::TauriRenderer]
/// to produce a self-contained HTML string from the layout model.
/// This is called whenever the form's state changes and the webview
/// needs to reflect the update.
#[command]
pub fn update_form(handle: u32) -> String {
    layout::render(handle, &layout::renderer::TauriRenderer)
}

/// Result of starting a project from the webview.
#[derive(Debug, Clone, serde::Serialize)]
pub struct RunProjectStatus {
    /// Whether the project started and its startup procedure (`Sub Main` or
    /// `Form_Load`) completed.
    pub started: bool,
    /// The error message when startup failed. Procedures are still merged
    /// into the interpreter, so control event handlers remain callable.
    pub error: Option<String>,
}

/// Tauri command: start the project associated with the given engine handle.
///
/// Runs the project synchronously on the calling thread: procedures from all
/// modules, classes, and forms are merged into the interpreter, module-level
/// statements execute, and the startup procedure runs.
///
/// The command resolves only once startup completes so the webview can attach
/// event bindings against a fully populated procedure map.
#[command]
pub fn run_project(engine_handle: EngineHandle) -> Option<RunProjectStatus> {
    let engine = get_engine(engine_handle)?;
    let mut interp = engine.interpreter.lock().unwrap();
    let project = engine.project();
    match interp.run_project(&project) {
        Ok(()) => Some(RunProjectStatus {
            started: true,
            error: None,
        }),
        Err(e) => Some(RunProjectStatus {
            started: false,
            error: Some(e.error.to_string()),
        }),
    }
}

/// Dispatch `Form_Unload` on the engine's interpreter and print any
/// captured output (Debug.Print, Print) to stderr. Runtime-supplied
/// parameters (`Cancel`) default, so forms without unload code (no
/// `Form_Unload` procedure) are no-ops.
///
/// Wire this to the window close event so a form application runs its
/// unload handler before the webview goes away.
pub fn fire_form_unload(engine_handle: EngineHandle) {
    if let Some(engine) = get_engine(engine_handle) {
        let mut interp = engine.interpreter.lock().unwrap();
        let result = interp.dispatch_form_event("Form_Unload", Vec::new());
        // Drain whatever the unload procedure printed, even on a lookup
        // error (missing handler), mirroring the `form_event` command.
        let output = interp.drain_output();
        eprint!("{output}");
        if let Err(e) = result {
            // A form without a `Form_Unload` procedure is the common case:
            // the failed lookup is not an error worth reporting.
            if e.error.number != vb6core::error::err_number::SUB_OR_FUNCTION_NOT_DEFINED {
                eprintln!("Form_Unload dispatch failed: {}", e.error);
            }
        }
    }
}

/// Tauri command: stop the engine identified by the given handle.
///
/// Sends a [`Stop`][TauriCommand::Stop] command to the background
/// thread and removes the engine from the global store.
#[command]
pub fn stop_engine(engine_handle: EngineHandle) -> bool {
    if let Some(engine) = remove_engine(engine_handle) {
        engine.stop();
        true
    } else {
        false
    }
}

/// Result of dispatching a form control event.
#[derive(Debug, Clone, serde::Serialize)]
pub struct FormEventResult {
    /// Whether the event handler completed successfully.
    pub status: FormEventStatus,
    /// The interpreter's captured output (Debug.Print, Print) since the last output poll.
    pub output: String,
}

/// Event dispatch status returned after calling a form control event handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum FormEventStatus {
    /// The event handler completed successfully.
    Handled,
    /// The program was terminated (End statement) during event handling.
    Terminated,
}

/// Tauri command: dispatch a form control event to the engine's interpreter.
///
/// Constructs a procedure name from `{control}_{event}` (e.g.
/// `cmdOK_Click`) and calls it as a sub procedure on the interpreter.
/// This simulates a user interaction with a rendered form control.
///
/// Prints the interpreter's captured output (Debug.Print, Print) to stderr
/// so the user can see it in the terminal.
#[command]
pub fn form_event(engine_handle: EngineHandle, control: String, event: String) -> FormEventResult {
    if let Some(engine) = get_engine(engine_handle) {
        let proc_name = format!("{}_{}", control, event);
        let mut interp = engine.interpreter.lock().unwrap();
        match interp.dispatch_form_event(&proc_name, vec![]) {
            Ok(_) => {
                let output = interp.drain_output();
                eprint!("{}", output);
                FormEventResult {
                    status: FormEventStatus::Handled,
                    output: String::new(),
                }
            }
            Err(e) => {
                eprintln!(
                    "Event handler error for '{}_{}': {}",
                    control, event, e.error
                );
                let output = interp.drain_output();
                eprint!("{}", output);
                FormEventResult {
                    status: FormEventStatus::Handled,
                    output: String::new(),
                }
            }
        }
    } else {
        FormEventResult {
            status: FormEventStatus::Handled,
            output: String::new(),
        }
    }
}

/// Tauri command: replay the program's pending control-property writes onto
/// the layout model of the form rendered under `form_handle`.
///
/// Control writes (`lblStatus.Caption = ...`) land in the interpreter's
/// control snapshot; without this step a re-render of the layout model still
/// shows the values baked into the `.frm`. Call after `run_project` (which
/// runs `Form_Load`) and after every `form_event`, then re-render with
/// [`update_form`]. The drain empties the pending set, so a second call
/// right after the first reports no changes.
#[command]
pub fn flush_control_updates(engine_handle: EngineHandle, form_handle: u32) -> bool {
    let Some(engine) = get_engine(engine_handle) else {
        return false;
    };
    let mut interp = engine.interpreter.lock().unwrap();
    let updates = interp.take_control_updates();
    if updates.is_empty() {
        return false;
    }
    crate::layout_apply::apply_control_updates(form_handle, &updates);
    true
}

/// Tauri command: push a user-edited control value into the interpreter.
///
/// The page's event handlers sync text boxes (`Text`) and checkbox/radio
/// toggles (`Value`) before dispatching any event, so a `Text1_Change` body
/// reads `Text1.Text` and an `X_Click` body reads `chkX.Value` as the user
/// left them. The write marks the control dirty, so [`flush_control_updates`]
/// also replays the edited value back onto the layout model and a re-render
/// keeps it.
#[command]
pub fn set_control_value(
    engine_handle: EngineHandle,
    control: String,
    property: String,
    value: String,
) -> bool {
    let Some(engine) = get_engine(engine_handle) else {
        return false;
    };
    let mut interp = engine.interpreter.lock().unwrap();
    interp.set_control_value(&control, &property, &value)
}

/// Tauri command: get the current output text from the engine's interpreter.
///
/// Returns the concatenated `Debug.Print` / `Print` output captured so
/// far. The frontend may call this periodically to poll for new output.
#[command]
pub fn get_output(engine_handle: EngineHandle) -> String {
    if let Some(engine) = get_engine(engine_handle) {
        let interp = engine.interpreter.lock().unwrap();
        interp.output_text()
    } else {
        String::new()
    }
}

/// Tauri command: set a global variable in the engine's interpreter.
#[command]
pub fn set_variable(engine_handle: EngineHandle, name: String, value: String) -> bool {
    if let Some(engine) = get_engine(engine_handle) {
        let mut interp = engine.interpreter.lock().unwrap();
        interp.set_global(&name, VBVariant::String(value));
        true
    } else {
        false
    }
}

/// Tauri command: get the value of a global variable from the engine's interpreter.
#[command]
pub fn get_variable(engine_handle: EngineHandle, name: String) -> Option<String> {
    if let Some(engine) = get_engine(engine_handle) {
        let interp = engine.interpreter.lock().unwrap();
        if let Some(value) = interp.global(&name) {
            return Some(variant_to_string(value));
        }
    }
    None
}

/// A single form event binding returned to the frontend.
///
/// Represents one control event handler mapping: a `{control, event}` pair
/// pointing to a procedure name in the VB6 code.
#[derive(Clone, serde::Serialize, Debug)]
pub struct FormEventBinding {
    /// The VB6 control name (e.g. "cmdOK").
    pub control: String,
    /// The event name (e.g. "Click", "Change").
    pub event: String,
    /// The full procedure name (e.g. "cmdOK_Click").
    pub procedure: String,
}

/// Tauri command: get all event bindings for a form by layout handle.
///
/// Returns a list of `{control, event, procedure}` tuples that the frontend
/// can use to attach DOM event listeners to rendered controls. The bindings
/// are read directly from the `LayoutForm.event_procedures` field that was
/// computed during `load_form()`.
#[command]
pub fn form_event_bindings(form_handle: u32) -> Vec<FormEventBinding> {
    layout::get_form(form_handle, |form| {
        form.event_procedures
            .iter()
            .map(|p| FormEventBinding {
                control: p.control.clone(),
                event: p.event.clone(),
                procedure: p.procedure.clone(),
            })
            .collect()
    })
    .unwrap_or_default()
}

/// A response returned by the `page_ready` IPC command.
#[derive(Clone, serde::Serialize, Debug)]
pub struct PageReadyResponse {
    /// The form HTML markup to inject into rootEl.
    pub form_html: String,
    /// The VB6 form name (e.g. "Form1").
    pub form_name: String,
    /// The engine handle for the background interpreter.
    pub engine_handle: EngineHandle,
}

/// Tauri command: called by the frontend when the page is ready to receive the
/// full form HTML.
///
/// Returns the form HTML markup (without the surrounding shell HTML) along with
/// the form name and engine handle. The frontend injects the markup into rootEl.
///
/// This avoids embedding the HTML as a string literal in the initial page —
/// it flows through the IPC response layer where JSON serialization handles
/// all escaping automatically.
#[command]
pub fn page_ready() -> Option<PageReadyResponse> {
    eprintln!("page_ready command called");
    let form_html = get_form_html();
    eprintln!("  form_html is_none: {}", form_html.is_none());
    if let Some(ref html) = form_html {
        eprintln!("  form_html length: {}", html.len());
        eprintln!("  form_html preview: {:.200}", html);
    }
    let (form_name, engine_handle) = get_page_ready_info()?;
    eprintln!(
        "  returning form_name={}, engine_handle={}",
        form_name, engine_handle
    );
    Some(PageReadyResponse {
        form_html: form_html.unwrap_or_default(),
        form_name,
        engine_handle,
    })
}

fn get_page_ready_info() -> Option<(String, EngineHandle)> {
    PAGE_READY_INFO
        .get()
        .map(|(name, handle)| (name.clone(), *handle))
}

fn get_form_html() -> Option<String> {
    FORM_HTML.get().cloned()
}

/// Stores the form HTML markup for the `page_ready` command.
static FORM_HTML: OnceLock<String> = OnceLock::new();

/// Stores form name and engine handle for the `page_ready` command.
static PAGE_READY_INFO: OnceLock<(String, EngineHandle)> = OnceLock::new();

/// Set the form HTML markup and page-ready info for later retrieval.
pub fn set_page_ready_info(form_html: String, form_name: String, engine_handle: EngineHandle) {
    FORM_HTML.set(form_html).ok();
    PAGE_READY_INFO.set((form_name, engine_handle)).ok();
}

// ---------------------------------------------------------------------------
// HTML snapshot
// ---------------------------------------------------------------------------

/// Tauri command: generate a complete HTML snapshot of all loaded VB6 forms.
///
/// Returns a self-contained HTML document that includes:
/// - The full VB6 CSS stylesheet
/// - Rendered HTML for every loaded form
/// - Debug metadata (form names, handles, dimensions, visibility, child counts)
///
/// The output is designed for debugging — it can be saved to disk and opened
/// in any browser to inspect the exact DOM structure and styles.
///
/// Arguments:
/// - `title` — Optional title for the HTML document
#[command]
pub fn snapshot_html(title: Option<String>) -> String {
    match vb6runtime::layout::build_html_snapshot() {
        Ok(snapshot) => vb6runtime::layout::html_to_document(&snapshot, title.as_deref()),
        Err(e) => format!(
            "<!DOCTYPE html>\n<html><head><title>Snapshot Error</title></head><body><h1>Snapshot Error</h1><pre>{}</pre></body></html>",
            e
        ),
    }
}

// ---------------------------------------------------------------------------
// Variant serialization helper
// ---------------------------------------------------------------------------

fn variant_to_string(value: &VBVariant) -> String {
    match value {
        VBVariant::String(s) => s.clone(),
        VBVariant::Double(d) => d.to_string(),
        VBVariant::Boolean(b) => b.to_string(),
        VBVariant::Integer(i) => i.to_string(),
        VBVariant::Long(l) => l.to_string(),
        VBVariant::Byte(b) => b.to_string(),
        VBVariant::Single(s) => s.to_string(),
        VBVariant::Currency(c) => c.to_string(),
        VBVariant::Decimal(value) => {
            let negative = value.coefficient() < 0;
            let digits = value.coefficient().unsigned_abs().to_string();
            let scale = usize::from(value.scale());
            let number = if scale == 0 {
                digits
            } else if digits.len() <= scale {
                format!("0.{}{}", "0".repeat(scale - digits.len()), digits)
            } else {
                let split = digits.len() - scale;
                format!("{}.{}", &digits[..split], &digits[split..])
            };
            if negative {
                format!("-{number}")
            } else {
                number
            }
        }
        VBVariant::Date(d) => d.to_string(),
        VBVariant::Empty | VBVariant::Null | VBVariant::Nothing => String::new(),
        VBVariant::Error(e) => format!("Error {}: {}", e.number, e.description),
        VBVariant::Object(_) => "[Object]".to_string(),
        VBVariant::Array(_) => "[Array]".to_string(),
    }
}
