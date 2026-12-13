//! The interpreter engine.
//!
//! [`Interpreter`] owns the global scope, the call frame stack, and the
//! loaded program. Statements and expressions are executed directly against
//! the CST (see [`crate::eval`] and [`crate::exec`]).
//!
//! Submodules hold the host-facing configuration knobs ([`config`]), the
//! debugger snapshot machinery ([`snapshots`], re-exported below so existing
//! `crate::interpreter::{DebugSnapshot, DebugVariable}` paths keep working),
//! and the built-in constant registration.

mod builtin_constants;
mod config;
mod controls;
mod snapshots;

pub(crate) use controls::ControlState;

pub use snapshots::{DebugSnapshot, DebugVariable};

use std::collections::HashMap;

use vb6core::error::VBError;
use vb6core::error::err_number;
use vb6core::types::VBType;
use vb6parse::files::ModuleFile;
use vb6runtime::VBVariant;
use vb6runtime::state::environment as env_state;
use vb6runtime::state::resources as resources_state;
use vb6runtime::state::settings as settings_state;

use crate::error::{RunError, RunResult};
use crate::program::Procedure;
use crate::scope::Scope;

/// The maximum execution step budget before the interpreter aborts.
pub const DEFAULT_STEP_LIMIT: u64 = 10_000_000;

/// A single active procedure call.
#[derive(Debug)]
pub(crate) struct Frame {
    /// The procedure name (original casing).
    pub(crate) name: String,
    /// Whether the procedure returns a value (Function).
    pub(crate) is_function: bool,
    /// Declared result type, used by MX `Return <expr>` conversions.
    pub(crate) return_type: VBType,
    /// Local variables for this call.
    pub(crate) locals: Scope,
    /// The value written to the function name (the return value).
    pub(crate) return_value: Option<VBVariant>,
}

/// Control-flow signal produced by statement execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flow {
    /// Proceed with the next statement.
    Next,
    /// `Exit For` / `Exit Do` / `Exit While`.
    BreakLoop,
    /// `Continue For` and `Continue Do`, propagated to the matching loop.
    ContinueFor,
    ContinueDo,
    /// `Exit Sub` / `Exit Function` / end of procedure body.
    Return,
    /// `End` statement: terminate the whole program.
    Terminate,
}

/// The VB6 interpreter.
#[derive(Debug)]
pub struct Interpreter {
    pub(crate) globals: Scope,
    pub(crate) frames: Vec<Frame>,
    pub(crate) procedures: HashMap<String, Procedure>,
    /// Completed lines of `Debug.Print`/`Print` output.
    pub(crate) output: Vec<String>,
    /// The partially accumulated current output line (before a newline).
    pub(crate) current_output: String,
    /// The module name from `Attribute VB_Name`.
    pub(crate) module_name: String,
    /// Number of leading source lines omitted from the CST, such as VB6
    /// header attributes.
    pub(crate) source_line_offset: usize,
    /// Total statement budget; aborts with an error when exhausted.
    pub(crate) step_limit: u64,
    /// Statements executed so far.
    pub(crate) steps: u64,
    /// Whether an `End` statement terminated the program.
    pub(crate) terminated: bool,
    /// 1-based line of the statement currently executing.
    pub(crate) current_stmt_line: usize,
    /// Byte range `[start, end)` of the specific source element being
    /// executed, when a snapshot should target a sub-line element. Consumed
    /// by the next snapshot capture.
    pub(crate) current_stmt_range: Option<(u32, u32)>,
    /// Optional debugger pause budget. When set, execution pauses before the
    /// next statement once `steps` reaches the configured value.
    pub(crate) pause_after_steps: Option<u64>,
    /// Whether execution should record statement-boundary snapshots.
    pub(crate) record_debug_snapshots: bool,
    /// Statement-boundary snapshots captured during the current run.
    pub(crate) debug_snapshots: Vec<DebugSnapshot>,
    /// Environment variables installed via [`Interpreter::set_environment`],
    /// written into the shared runtime snapshot at the start of every run.
    pub(crate) environment: HashMap<String, String>,
    /// Settings staged via [`Interpreter::set_setting`], written into the
    /// shared settings store at the start of every run.
    pub(crate) settings: Vec<(String, String, String, String)>,
    /// Whether the `Date` and `Time` statements are allowed to modify the
    /// real system clock.  When `false`, these statements write to an
    /// internal mock clock that advances in real time from the set point.
    /// Defaults to `true`.
    pub(crate) allow_system_time: bool,
    /// Optional initial date to set on the mock clock at the start of a run.
    /// Only used when `allow_system_time` is `false`.
    pub(crate) initial_date: Option<vb6runtime::civil::Date>,
    /// Optional initial time to set on the mock clock at the start of a run.
    /// Only used when `allow_system_time` is `false`.
    pub(crate) initial_time: Option<vb6runtime::civil::Time>,
    /// Path of the `.res` file staged via [`Interpreter::set_resource_file`],
    /// linked into the shared runtime at the start of every run so the
    /// `LoadRes*` functions can read it. `None` means the program has no
    /// resource file, as a VB6 project that never added one.
    pub(crate) resource_file: Option<String>,
    /// Active loop kinds scoped to the current procedure depth.
    pub(crate) active_loops: Vec<(LoopKind, usize)>,
    /// Form controls declared in loaded forms' `Begin … End` blocks, keyed by
    /// lowercased control name. Initialises member access (`Text1.Text`);
    /// populated by [`Interpreter::run_project`].
    pub(crate) controls: HashMap<String, ControlState>,
    /// Lowercased control names whose properties were written since the last
    /// [`Interpreter::take_control_updates`]; the playground renders the
    /// form once and then patches the DOM from those writes.
    pub(crate) dirty_controls: std::collections::HashSet<String>,
    /// Loaded form names (lowercased) mapped to the snapshot key holding the
    /// form's own state (`me`). Hosts address forms by name when hiding or
    /// unloading them; populated alongside `controls` by
    /// [`Interpreter::register_form_controls`].
    pub(crate) form_self_keys: HashMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoopKind {
    For,
    Do,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {
    /// Create a fresh interpreter.
    pub fn new() -> Self {
        Self {
            globals: Scope::new(),
            frames: Vec::new(),
            procedures: HashMap::new(),
            output: Vec::new(),
            current_output: String::new(),
            module_name: String::new(),
            source_line_offset: 0,
            step_limit: DEFAULT_STEP_LIMIT,
            steps: 0,
            terminated: false,
            current_stmt_line: 1,
            current_stmt_range: None,
            pause_after_steps: None,
            record_debug_snapshots: false,
            debug_snapshots: Vec::new(),
            environment: HashMap::new(),
            settings: Vec::new(),
            allow_system_time: true,
            initial_date: None,
            initial_time: None,
            resource_file: None,
            active_loops: Vec::new(),
            controls: HashMap::new(),
            dirty_controls: std::collections::HashSet::new(),
            form_self_keys: HashMap::new(),
        }
    }

    /// Set the maximum number of statements the interpreter will execute
    /// before aborting (prevents infinite loops). Defaults to
    /// [`DEFAULT_STEP_LIMIT`].
    pub fn set_step_limit(&mut self, limit: u64) {
        self.step_limit = limit;
    }

    /// Reset all interpreter state (globals, frames, output, program).
    pub fn clear(&mut self) {
        let step_limit = self.step_limit;
        let pause_after_steps = self.pause_after_steps;
        let record_debug_snapshots = self.record_debug_snapshots;
        let environment = std::mem::take(&mut self.environment);
        let settings = std::mem::take(&mut self.settings);
        let allow_system_time = self.allow_system_time;
        let initial_date = self.initial_date;
        let initial_time = self.initial_time;
        let resource_file = std::mem::take(&mut self.resource_file);
        *self = Self::new();
        self.step_limit = step_limit;
        self.pause_after_steps = pause_after_steps;
        self.record_debug_snapshots = record_debug_snapshots;
        self.environment = environment;
        self.settings = settings;
        self.allow_system_time = allow_system_time;
        self.initial_date = initial_date;
        self.initial_time = initial_time;
        self.resource_file = resource_file;
    }

    /// Pause execution before the next statement once this many statements
    /// have completed.
    pub fn set_pause_after_steps(&mut self, pause_after_steps: Option<u64>) {
        self.pause_after_steps = pause_after_steps;
    }

    /// Enable or disable statement-boundary snapshot recording.
    pub fn set_record_debug_snapshots(&mut self, enabled: bool) {
        self.record_debug_snapshots = enabled;
        self.debug_snapshots.clear();
    }
    /// Execute a VB6 module from source text.
    pub fn run_source(&mut self, source: &str) -> RunResult<()> {
        let source_file = vb6parse::io::SourceFile::from_string("module.bas", source);
        let module = ModuleFile::parse(&source_file).unwrap_or_fail();
        self.run_module(&module)
    }

    /// Execute a parsed module.
    pub fn run_module(&mut self, module: &ModuleFile) -> RunResult<()> {
        self.clear();
        // Register built-in VB6 data constants (vbCrLf, vbTab, etc.)
        self.register_builtin_constants();
        // Apply the interpreter's environment overrides on top of the shared
        // runtime snapshot so `Environ$` sees them during this run.
        for (name, value) in &self.environment {
            env_state::set_env(name, value);
        }
        // Apply staged settings on top of the shared settings store so
        // `GetSetting` sees them during this run. Failures are ignored when
        // there is no store location (e.g. wasm) — staged settings still win
        // in [`Interpreter::get_setting`].
        for (appname, section, key, value) in &self.settings {
            let _ = settings_state::set(appname, section, key, value);
        }
        // Link the resource file so `LoadRes*` can read it. Re-linking drops
        // any cached parse, so a run always sees the file's current contents
        // even if the host rewrote it between runs.
        match &self.resource_file {
            Some(path) => resources_state::set_file(path),
            None => resources_state::clear(),
        }
        // Configure the clock. When the real clock is allowed the mock clock
        // stays at offset zero and reads from the system directly. When it
        // is disabled, snapshot the real time and apply any initial overrides.
        if !self.allow_system_time {
            vb6runtime::state::clock::reset();
            if let Some(date) = self.initial_date {
                vb6runtime::state::clock::set_date(date);
            }
            if let Some(time) = self.initial_time {
                vb6runtime::state::clock::set_time(time);
            }
        } else {
            vb6runtime::state::clock::reset();
        }
        let root = module.cst.to_root_node();
        let program = crate::program::build_program(&root, &module.name);
        self.module_name = module.name.clone();
        self.source_line_offset = module.line_offset;
        self.procedures = program.procedures;

        // Module-level statements (Dim/Const/Option/...) execute first.
        self.exec_statements(&program.root, 1)?;
        if self.terminated {
            return Ok(());
        }

        // Run the entry procedure.
        let entry = program.entry.clone();
        if let Some(procedure) = self.procedures.get(&entry).cloned() {
            if procedure.is_function {
                self.call_function(&procedure.name, Vec::new())?;
            } else {
                self.call_sub(&procedure.name, Vec::new())?;
            }
        }
        Ok(())
    }

    /// Execute a loaded VB6 project, running all module-level statements then
    /// calling the startup procedure.
    ///
    /// Procedures are merged from all modules, classes, and forms in the
    /// project. Module-level statements execute in VBP file order.
    pub fn run_project(&mut self, project: &crate::project::LoadedProject) -> RunResult<()> {
        self.clear();
        self.register_builtin_constants();

        for (name, value) in &self.environment {
            env_state::set_env(name, value);
        }
        for (appname, section, key, value) in &self.settings {
            let _ = settings_state::set(appname, section, key, value);
        }
        match &self.resource_file {
            Some(path) => resources_state::set_file(path),
            None => resources_state::clear(),
        }
        if !self.allow_system_time {
            vb6runtime::state::clock::reset();
            if let Some(date) = self.initial_date {
                vb6runtime::state::clock::set_date(date);
            }
            if let Some(time) = self.initial_time {
                vb6runtime::state::clock::set_time(time);
            }
        } else {
            vb6runtime::state::clock::reset();
        }

        // Merge all procedures from modules, classes, and forms.
        //
        // The file CST omits the leading attribute/header lines
        // (`line_offset`), so shift each file's procedure line numbers to make
        // them absolute. The procedure `line` seeds `current_stmt_line` (via
        // `call_sub`), and runtime errors report `current_stmt_line` directly,
        // so without the shift a form error would be reported at a CST-relative
        // line (e.g. line 2 instead of line 44).
        self.procedures.clear();

        for module in &project.modules {
            let root = module.parsed.cst.to_root_node();
            let mut program = crate::program::build_program(&root, &module.name);
            program.offset_procedure_lines(module.parsed.line_offset);
            self.procedures.extend(program.procedures);
        }

        for class in &project.classes {
            let root = class.parsed.cst.to_root_node();
            let mut program = crate::program::build_program(&root, &class.name);
            program.offset_procedure_lines(class.parsed.line_offset);
            self.procedures.extend(program.procedures);
        }

        for form in &project.forms {
            let root = form.parsed.cst.to_root_node();
            let mut program = crate::program::build_program(&root, &form.name);
            program.offset_procedure_lines(form.parsed.line_offset);
            self.procedures.extend(program.procedures);
            self.register_form_controls(&form.parsed.form);
        }

        // Module-level statements execute in VBP file order (modules only).
        // `source_line_offset` stays 0 because the shift above already bakes
        // the offset into every procedure; module roots start at the offset too.
        for entry in &project.file_entries {
            if let crate::project::ProjectFileEntry::Module { name, .. } = entry
                && let Some(mod_) = project.modules.iter().find(|m| m.name == *name)
            {
                let root = mod_.parsed.cst.to_root_node();
                self.module_name = mod_.name.clone();
                self.source_line_offset = 0;
                self.exec_statements(&root, 1 + mod_.parsed.line_offset)?;
                if self.terminated {
                    return Ok(());
                }
            }
        }

        if self.terminated {
            return Ok(());
        }

        // Run the startup procedure.
        // Extract (name, is_function) as owned values so the borrow on
        // `self.procedures` drops at the end of this match instead of
        // keeping the whole map live while we call back into `self`.
        let startup_call = match &project.startup_object {
            crate::project::StartupObject::SubMain {
                module_name,
                sub_name,
            } => {
                let key = sub_name.to_lowercase();
                if let Some(procedure) = self.procedures.get(&key) {
                    Some((procedure.name.clone(), procedure.is_function))
                } else if module_name.is_empty() {
                    self.procedures
                        .values()
                        .find(|p| p.name.to_lowercase() == "main")
                        .map(|p| (p.name.clone(), p.is_function))
                } else {
                    self.procedures
                        .values()
                        .find(|p| p.name == *sub_name)
                        .map(|p| (p.name.clone(), p.is_function))
                }
            }
            crate::project::StartupObject::Form { form_name } => {
                // VB6 names form event procedures with a literal `Form_`
                // prefix (regardless of the form's name), so `Form_Load` is
                // the canonical handler. The `{form_name}_load` shape is kept
                // as a fallback.
                self.procedures
                    .get("form_load")
                    .or_else(|| {
                        self.procedures
                            .get(&format!("{}_load", form_name.to_lowercase()))
                    })
                    .map(|p| (p.name.clone(), p.is_function))
            }
            crate::project::StartupObject::None => None,
        };

        if let Some((name, is_function)) = startup_call {
            if is_function {
                self.call_function(&name, Vec::new())?;
            } else {
                self.call_sub(&name, Vec::new())?;
            }
        }

        Ok(())
    }

    /// Merge a module's procedures and module-level statements into the
    /// interpreter without clearing existing state.
    ///
    /// Procedures from the module are added to the existing procedure map.
    /// Module-level statements execute immediately so that globals declared
    /// in the module are available right away.
    pub fn merge_module(&mut self, module: &ModuleFile) -> RunResult<()> {
        self.register_builtin_constants();
        let root = module.cst.to_root_node();
        let program = crate::program::build_program(&root, &module.name);
        self.procedures.extend(program.procedures);
        self.module_name = module.name.clone();
        self.source_line_offset = module.line_offset;
        self.exec_statements(&root, 1)?;
        Ok(())
    }

    /// Merge all procedures from a loaded project into the interpreter
    /// without clearing existing state.
    ///
    /// Procedures are merged from modules, classes, and forms. Module-level
    /// statements of modules execute immediately.
    pub fn merge_project(&mut self, project: &crate::project::LoadedProject) -> RunResult<()> {
        self.register_builtin_constants();
        self.procedures.clear();

        for module in &project.modules {
            let root = module.parsed.cst.to_root_node();
            let program = crate::program::build_program(&root, &module.name);
            self.procedures.extend(program.procedures);
            self.module_name = module.name.clone();
            self.source_line_offset = module.parsed.line_offset;
            self.exec_statements(&root, 1)?;
            if self.terminated {
                return Ok(());
            }
        }

        for class in &project.classes {
            let root = class.parsed.cst.to_root_node();
            let program = crate::program::build_program(&root, &class.name);
            self.procedures.extend(program.procedures);
        }

        for form in &project.forms {
            let root = form.parsed.cst.to_root_node();
            let program = crate::program::build_program(&root, &form.name);
            self.procedures.extend(program.procedures);
        }

        Ok(())
    }

    /// Find and call the entry procedure (Sub Main) from the merged
    /// procedures, if one is present.
    pub fn run_startup(&mut self) -> RunResult<()> {
        let entry = self.procedures.get("main").cloned();
        if let Some(proc) = entry {
            if proc.is_function {
                self.call_function(&proc.name, Vec::new())?;
            } else {
                self.call_sub(&proc.name, Vec::new())?;
            }
        }
        Ok(())
    }

    /// The completed `Debug.Print`/`Print` output lines.
    pub fn output(&self) -> &[String] {
        &self.output
    }

    /// Drain all accumulated output (completed lines plus the current
    /// partial line) and clear the output buffers in one shot.
    ///
    /// The interpreter playground appends the returned text to the current
    /// output display so that each execution step or form event shows only
    /// its own contribution rather than replacing the entire history.
    pub fn drain_output(&mut self) -> String {
        let mut text = self.output.join("\n");
        if !self.current_output.is_empty() {
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(&self.current_output);
            self.current_output.clear();
        }
        self.output.clear();
        if !text.is_empty() {
            text.push('\n');
        }
        text
    }

    /// The output as a single string with newlines between lines.
    pub fn output_text(&self) -> String {
        let mut text = self.output.join("\n");
        if !self.current_output.is_empty() {
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(&self.current_output);
        }
        text
    }

    /// The module-level (global) scope.
    pub fn globals(&self) -> &Scope {
        &self.globals
    }

    /// Look up a global variable's value.
    pub fn global(&self, name: &str) -> Option<&VBVariant> {
        self.globals.get(name)
    }

    /// Declare or overwrite a global variable before execution.
    pub fn set_global(&mut self, name: &str, value: VBVariant) {
        self.globals.declare(name, value);
    }

    /// Whether an `End` statement terminated execution.
    pub fn is_terminated(&self) -> bool {
        self.terminated
    }

    /// The number of statements executed so far.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// The line of the statement about to execute, or the most recently
    /// executed line after completion.
    pub fn current_line(&self) -> usize {
        self.current_stmt_line + self.source_line_offset
    }

    /// Seed the control snapshots for member access (`Text1.Text`) from the
    /// form file's parsed `Begin … End` control blocks.
    fn register_form_controls(&mut self, root: &vb6parse::language::FormRoot) {
        let controls = match root {
            vb6parse::language::FormRoot::Form(form) => &form.controls,
            vb6parse::language::FormRoot::MDIForm(form) => &form.controls,
        };
        for control in controls {
            self.register_control_snapshots(control);
        }
        // A fresh set of snapshots: don't carry dirty entries across runs.
        self.dirty_controls.clear();
        // `Me` member access inside form procedures (`Me.Caption`) resolves
        // through the same snapshot path as control member access, so seed
        // the form's own properties under that key too.
        if let vb6parse::language::FormRoot::Form(form) = root {
            let state = controls::form_state(form);
            self.controls.insert("me".to_string(), state);
            // VB6 also addresses the form itself by name (`Form1.Caption`,
            // `Form1.Hide`), and hosts hide or unload forms under that name:
            // seed a second copy of the form's state under the name and
            // record the snapshot key that holds the form's state.
            self.controls
                .insert(form.name.to_lowercase(), controls::form_state(form));
            self.form_self_keys
                .insert(form.name.to_lowercase(), "me".to_string());
        }
    }

    /// Seed one control's snapshot, plus those of any controls nested
    /// inside it: a `Frame`/`PictureBox` holds its children, and code
    /// addresses them by bare name like any other control.
    fn register_control_snapshots(&mut self, control: &vb6parse::language::Control) {
        let state = controls::control_state(control);
        self.controls.insert(control.name().to_lowercase(), state);
        if let Some(children) = control.children() {
            for child in children {
                self.register_control_snapshots(child);
            }
        }
    }

    /// Read a control property snapshot. Returns `None` when `control` is not
    /// a control of a loaded form or the property is unknown.
    pub(crate) fn control_property(&self, control: &str, property: &str) -> Option<VBVariant> {
        let state = self.controls.get(&control.to_lowercase())?;
        let key = property.to_lowercase();
        // `ListCount` is the length of the control's list (items appended by
        // `AddItem`), derived rather than stored in `props`.
        if key == "listcount" && matches!(state.type_name, "ComboBox" | "ListBox") {
            return Some(VBVariant::Long(state.list.len() as i32));
        }
        state.props.get(&key).cloned()
    }

    /// Dispatch a control method call (`cboItems.AddItem "Item 1"`): the
    /// receiver is a form control and `method` is one of its methods. Only
    /// the list operations `ComboBox`/`ListBox` support, plus `Hide`/`Show`
    /// on a form; an unsupported method errors 438, rather than the 35 a
    /// name lookup miss gives.
    pub(crate) fn call_control_method(
        &mut self,
        control: &str,
        method: &str,
        args: &[VBVariant],
    ) -> Result<(), VBError> {
        let Some(state) = self.controls.get_mut(&control.to_lowercase()) else {
            return Err(VBError::with_description(
                err_number::OBJECT_DOESNT_SUPPORT_PROPERTY_OR_METHOD,
                format!("'{control}' is not a control"),
            ));
        };
        // `Form1.Hide`/`Form1.Show` flip the form's own `Visible` snapshot;
        // a full `Show` would also reload, which the state snapshot is not.
        let form_toggle =
            state.type_name == "Form" && matches!(method.to_lowercase().as_str(), "hide" | "show");
        let form_visible = VBVariant::Boolean(method.eq_ignore_ascii_case("show"));
        match (state.type_name, method.to_lowercase().as_str()) {
            ("ComboBox" | "ListBox", "additem") => {
                let item = args
                    .first()
                    .cloned()
                    .unwrap_or_else(|| VBVariant::String(String::new()));
                state.list.push(item);
            }
            ("ComboBox" | "ListBox", "clear") => {
                state.list.clear();
            }
            ("Form", "hide" | "show") => {
                state
                    .props
                    .insert("visible".to_string(), form_visible.clone());
            }
            (type_name, _) => {
                return Err(VBError::with_description(
                    err_number::OBJECT_DOESNT_SUPPORT_PROPERTY_OR_METHOD,
                    format!("'{method}' is not a property or method of {type_name} '{control}'"),
                ));
            }
        }
        // The list contents changed: the control's drained updates must
        // include them, so a host UI re-renders the option list.
        self.dirty_controls.insert(control.to_lowercase());
        // `Me` addresses the same form as its name: flip the `Me` copy too so
        // `Me.Visible` follows `Form1.Hide`.
        if form_toggle && let Some(me) = self.controls.get_mut("me") {
            me.props.insert("visible".to_string(), form_visible);
            self.dirty_controls.insert("me".to_string());
        }
        Ok(())
    }

    /// Whether `control` is a control of a loaded form.
    pub(crate) fn is_form_control(&self, control: &str) -> bool {
        self.controls.contains_key(&control.to_lowercase())
    }

    /// Update a control property snapshot, coercing `value` to the current
    /// type of the property. Returns `false` for unknown controls/properties.
    pub(crate) fn set_control_property(
        &mut self,
        control: &str,
        property: &str,
        value: VBVariant,
    ) -> bool {
        let Some(state) = self.controls.get_mut(&control.to_lowercase()) else {
            return false;
        };
        let key = property.to_lowercase();
        let Some(existing) = state.props.get(&key) else {
            return false;
        };
        let coerced = match existing {
            VBVariant::Boolean(_) => VBVariant::Boolean(value.as_bool().unwrap_or(false)),
            VBVariant::Long(_) => value
                .as_i32()
                .map(VBVariant::Long)
                .unwrap_or(VBVariant::Long(0)),
            VBVariant::String(_) => VBVariant::String(value.as_string().unwrap_or_default()),
            _ => value,
        };
        state.props.insert(key, coerced);
        self.dirty_controls.insert(control.to_lowercase());
        true
    }

    /// Drain the control properties written by the program. Each entry pairs a
    /// lowercased control and property key with the stringified value, letting
    /// a host UI (the playground) patch its rendered form after an event.
    pub fn take_control_updates(&mut self) -> Vec<(String, String, String)> {
        let mut updates = Vec::new();
        for control in &self.dirty_controls {
            if let Some(state) = self.controls.get(control) {
                // `Value` aliases `Text` on a TextBox: emitting both would
                // write the same DOM property twice in HashMap order.
                let alias_value = state.props.contains_key("text");
                for (property, value) in &state.props {
                    if property == "value" && alias_value {
                        continue;
                    }
                    if let Ok(value) = value.as_string() {
                        updates.push((control.clone(), property.clone(), value));
                    }
                }
                // The list contents mutated by `AddItem`/`Clear` travel with
                // the control's updates as one whole-list value: the host
                // rebuilds the rendered option list. Items are joined with
                // newlines; an empty list drains as the empty string.
                if matches!(state.type_name, "ComboBox" | "ListBox") {
                    let items: Vec<String> = state
                        .list
                        .iter()
                        .map(|item| item.as_string().unwrap_or_default())
                        .collect();
                    updates.push((control.clone(), "list".to_string(), items.join("\n")));
                }
            }
        }
        self.dirty_controls.clear();
        updates
    }

    /// Update a control property from a JavaScript-supplied (DOM) value.
    /// Unknown controls and read-only properties return `false`.
    pub fn set_control_value(&mut self, control: &str, property: &str, value: &str) -> bool {
        self.set_control_property(control, property, VBVariant::String(value.to_string()))
    }

    /// Read a control property snapshot as a string, for host/debug UIs.
    pub fn get_control_value(&self, control: &str, property: &str) -> Option<String> {
        self.control_property(control, property)
            .and_then(|value| value.as_string().ok())
    }

    /// The currently executing procedure, when inside a procedure body.
    pub fn current_procedure(&self) -> Option<&str> {
        self.frames.last().map(|frame| frame.name.as_str())
    }

    /// The current frame locals, when inside a procedure body.
    pub fn current_locals(&self) -> Option<&Scope> {
        self.frames.last().map(|frame| &frame.locals)
    }

    /// Recorded statement-boundary snapshots for the current run.
    pub fn debug_snapshots(&self) -> &[DebugSnapshot] {
        &self.debug_snapshots
    }
    /// The name of the currently executing procedure (empty at module level).
    pub(crate) fn current_procedure_name(&self) -> String {
        self.frames
            .last()
            .map(|f| f.name.clone())
            .unwrap_or_default()
    }

    /// Charge one step against the execution budget.
    pub(crate) fn step(&mut self) -> RunResult<()> {
        if self.record_debug_snapshots {
            self.capture_debug_snapshot();
        }
        self.advance_steps()
    }

    /// Charge one step against the budget without capturing a snapshot.
    ///
    /// Used for statements that emit their own element-level trace snapshots
    /// (loops), avoiding a duplicate whole-line highlight at their start.
    pub(crate) fn step_without_snapshot(&mut self) -> RunResult<()> {
        self.advance_steps()
    }

    /// Charge one step against the execution budget, marking the snapshot
    /// with a sub-line cursor over `range`.
    ///
    /// When debug snapshots are not being recorded this behaves exactly like
    /// [`Interpreter::step`], so plain executions are unaffected.
    pub(crate) fn step_marked(&mut self, range: Option<(u32, u32)>) -> RunResult<()> {
        if self.record_debug_snapshots {
            self.current_stmt_range = range;
            self.capture_debug_snapshot();
        }
        self.advance_steps()
    }

    /// Enforce the pause budget, increment the step counter, and enforce the
    /// statement limit.
    fn advance_steps(&mut self) -> RunResult<()> {
        if self
            .pause_after_steps
            .is_some_and(|pause_after_steps| self.steps >= pause_after_steps)
        {
            return Err(RunError::debug_pause()
                .at_line(self.current_stmt_line)
                .in_procedure(&self.current_procedure_name()));
        }

        self.steps += 1;
        if self.steps > self.step_limit {
            return Err(RunError::err_number(28).at_line(self.current_stmt_line));
            // Out of stack space
        }
        Ok(())
    }

    /// Invoke a Sub procedure, returning its control-flow signal.
    pub(crate) fn call_sub(&mut self, name: &str, args: Vec<VBVariant>) -> RunResult<Flow> {
        let procedure = self.lookup_procedure(name)?;
        let body = procedure.body.clone();
        let body_line = procedure.line + 1;
        let entry_line = procedure.line;
        let end_line = procedure.end_line;
        self.push_frame(procedure, args)?;

        if self.record_debug_snapshots {
            self.current_stmt_line = entry_line;
            self.capture_debug_snapshot();
        }

        let result = match body {
            Some(body_node) => self.exec_statements(&body_node, body_line),
            None => Ok(Flow::Next),
        };

        let normal_end = matches!(&result, Ok(Flow::Next));
        if normal_end {
            // A normal return leaves the reported position on the
            // procedure's closing line so the final highlight lands on
            // `End Sub` rather than the last body statement. In trace mode
            // this is also captured as a snapshot.
            self.current_stmt_line = end_line;
            if self.record_debug_snapshots {
                self.capture_debug_snapshot();
            }
        }
        self.frames.pop();

        match result {
            Ok(Flow::Terminate) => Ok(Flow::Terminate),
            Ok(_) => Ok(Flow::Next),
            Err(e) => Err(e),
        }
    }

    /// Invoke a form event handler. Unlike a direct call, an event dispatch
    /// may omit parameters the runtime would supply (e.g. the `Cancel` of
    /// `Form_Unload(Cancel As Integer)`); missing parameters default to the
    /// type's default value, just like VB6's runtime passing `0` in.
    pub(crate) fn call_event_sub(&mut self, name: &str, args: Vec<VBVariant>) -> RunResult<Flow> {
        let params = self.lookup_procedure(name)?.params;
        let mut filled = args;
        for param in params.iter().skip(filled.len()) {
            filled.push(VBVariant::default_for_type(&param.ty));
        }
        self.call_sub(name, filled)
    }

    /// Public entry point for host UIs (playground, Tauri) to dispatch a
    /// form event handler. Unlike a direct call, an event dispatch may omit
    /// parameters the runtime would supply.
    ///
    /// A handler that is simply not defined is VB6's "nothing to run": the
    /// dispatch is a silent no-op, since host UIs (form close buttons,
    /// control event wiring) fire events without knowing whether a body
    /// exists. Only a *runtime* error inside a defined handler is reported.
    pub fn dispatch_form_event(&mut self, name: &str, args: Vec<VBVariant>) -> RunResult<()> {
        if !self.procedures.contains_key(&name.to_lowercase()) {
            return Ok(());
        }
        self.call_event_sub(name, args).map(|_| ())
    }

    /// Hide a loaded form by name (VB6 `FormX.Hide`): writes `Visible`
    /// `False` through the form's own state snapshot, so hosts that re-render
    /// or drain updates (playground, Tauri) hide the form. Returns `false`
    /// when `name` does not address a loaded form.
    pub fn hide_form(&mut self, name: &str) -> bool {
        self.set_form_visible(name, false)
    }

    /// Unload a loaded form by name (VB6 `Unload FormX`, `Unload Me`):
    /// dispatches `Form_Unload` first (a missing handler is a silent no-op,
    /// like the host close button), then hides the form. Afterwards `name`
    /// no longer addresses a loaded form, so a second `unload_form` reports
    /// `false`.
    ///
    /// A `Cancel` assigned in a `Form_Unload` handler cannot abort the unload
    /// yet: event parameters arrive by value.
    pub fn unload_form(&mut self, name: &str) -> RunResult<bool> {
        let lower = name.to_lowercase();
        if !self.form_self_keys.contains_key(&lower) {
            return Ok(false);
        }
        self.dispatch_form_event("Form_Unload", Vec::new())?;
        let unloaded = self.set_form_visible(name, false);
        self.form_self_keys.remove(&lower);
        Ok(unloaded)
    }

    /// Write `Visible` on the form's own state: through the snapshot key that
    /// holds it (`me`) and through the copy seeded under the form's name, so
    /// the two stay in step.
    fn set_form_visible(&mut self, name: &str, visible: bool) -> bool {
        let lower = name.to_lowercase();
        let Some(snapshot_key) = self.form_self_keys.get(&lower).cloned() else {
            return false;
        };
        let value = VBVariant::Boolean(visible);
        let written = self.set_control_property(&snapshot_key, "Visible", value.clone());
        if snapshot_key != lower {
            self.set_control_property(&lower, "Visible", value);
        }
        written
    }

    /// Invoke a Function procedure, returning its result value.
    pub(crate) fn call_function(
        &mut self,
        name: &str,
        args: Vec<VBVariant>,
    ) -> RunResult<VBVariant> {
        let procedure = self.lookup_procedure(name)?;
        let return_type = procedure.return_type.clone();
        let body = procedure.body.clone();
        let body_line = procedure.line + 1;
        let entry_line = procedure.line;
        let end_line = procedure.end_line;
        self.push_frame(procedure, args)?;

        if self.record_debug_snapshots {
            self.current_stmt_line = entry_line;
            self.capture_debug_snapshot();
        }

        let result = match body {
            Some(body_node) => self.exec_statements(&body_node, body_line),
            None => Ok(Flow::Next),
        };
        let return_value = self.frames.last().and_then(|f| f.return_value.clone());
        let normal_end = matches!(&result, Ok(Flow::Next));
        if normal_end {
            // Same as `call_sub`: a normal return leaves the reported
            // position on the procedure's `End Function` line.
            self.current_stmt_line = end_line;
            if self.record_debug_snapshots {
                self.capture_debug_snapshot();
            }
        }
        self.frames.pop();

        match result {
            Ok(Flow::Terminate) => {
                self.terminated = true;
                Ok(return_value.unwrap_or_else(|| VBVariant::default_for_type(&return_type)))
            }
            Ok(_) => Ok(return_value.unwrap_or_else(|| VBVariant::default_for_type(&return_type))),
            Err(e) => Err(e),
        }
    }

    /// Fetch a procedure by name, or error 35.
    fn lookup_procedure(&self, name: &str) -> RunResult<Procedure> {
        self.procedures
            .get(&name.to_lowercase())
            .cloned()
            .ok_or_else(|| {
                RunError::new(VBError::new(err_number::SUB_OR_FUNCTION_NOT_DEFINED))
                    .at_line(self.current_stmt_line)
                    .in_procedure(&self.current_procedure_name())
            })
    }

    /// Push a frame for `procedure`, binding its parameters.
    fn push_frame(&mut self, procedure: Procedure, args: Vec<VBVariant>) -> RunResult<()> {
        let mut frame = Frame {
            name: procedure.name.clone(),
            is_function: procedure.is_function,
            return_type: procedure.return_type.clone(),
            locals: Scope::new(),
            return_value: None,
        };
        for (index, param) in procedure.params.iter().enumerate() {
            let value = match args.get(index) {
                Some(value) => crate::exec::coerce(value.clone(), &param.ty),
                None => {
                    if param.optional {
                        VBVariant::default_for_type(&param.ty)
                    } else {
                        return Err(RunError::new(VBError::new(
                            err_number::WRONG_NUMBER_OF_ARGUMENTS,
                        ))
                        .at_line(self.current_stmt_line));
                    }
                }
            };
            frame.locals.declare(&param.name, value);
        }
        self.frames.push(frame);
        Ok(())
    }
}
