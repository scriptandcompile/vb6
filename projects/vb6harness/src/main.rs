//! vb6harness - Test harness for running and comparing VB6 tool outputs against golden files
//!
//! This crate provides a CLI binary for running a corpus of VB6 test modules
//! through multiple engines and comparing their output against committed golden files.
//! For library usage, see `vb6interpret` and `vb6compile` instead.

mod compare;
mod engines;
mod golden;
mod report;
mod runner;
mod suite;
mod visual;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand, ValueEnum};
use engines::Engine;
use engines::compiler::CompilerEngine;
use engines::interpreter::InterpreterEngine;
use engines::vb6::Vb6Engine;
use runner::Runner;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Default relative location of the test suite, resolved against the
/// workspace root.
const DEFAULT_SUITE_DIR: &str = "tests/suite";

/// Default relative location of the committed golden files.
const DEFAULT_GOLDEN_DIR: &str = "tests/golden";

/// Default relative location of the visual form corpus.
const DEFAULT_VISUAL_FORMS_DIR: &str = "tests/visual/forms";

/// Default relative location of the committed visual golden files.
const DEFAULT_VISUAL_GOLDEN_DIR: &str = "tests/visual/golden";

/// Floating-point tolerance used when comparing numeric output lines.
pub const DEFAULT_TOLERANCE: f64 = 1e-12;

#[derive(Parser)]
#[command(name = "vb6harness")]
#[command(about = "Differential test harness for the VB6 interpreter and compiler", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the test suite and compare engine output against the goldens.
    Run {
        /// Test suite directory (absolute, or relative to the workspace root).
        #[arg(long)]
        suite: Option<PathBuf>,

        /// Golden file directory (absolute, or relative to the workspace root).
        #[arg(long)]
        golden_dir: Option<PathBuf>,

        /// Run only tests whose path contains this substring.
        #[arg(long)]
        test: Option<String>,

        /// Run only tests in this category.
        #[arg(long)]
        category: Option<String>,

        /// Also run against the legacy VB6 compiler (the Windows VM with
        /// the VB6 IDE).
        #[arg(long)]
        vb6: bool,

        /// Path to VB6.exe (defaults to the VB6_PATH environment variable).
        #[arg(long, env = "VB6_PATH")]
        vb6_path: Option<PathBuf>,

        /// Also run the compiler engine (skipped until vb6compile emits output).
        #[arg(long)]
        compiler: bool,

        /// Write a JUnit XML report to this path.
        #[arg(long)]
        junit: Option<PathBuf>,

        /// Print every test result, not just failures.
        #[arg(long)]
        verbose: bool,
    },

    /// Write golden files from an engine's output.
    UpdateGolden {
        /// Test suite directory (absolute, or relative to the workspace root).
        #[arg(long)]
        suite: Option<PathBuf>,

        /// Golden file directory (absolute, or relative to the workspace root).
        #[arg(long)]
        golden_dir: Option<PathBuf>,

        /// Engine whose output becomes the golden files.
        #[arg(long, value_enum, default_value_t = GoldenEngine::Interpreter)]
        engine: GoldenEngine,

        /// Path to VB6.exe (only used with `--engine vb6`).
        #[arg(long, env = "VB6_PATH")]
        vb6_path: Option<PathBuf>,
    },

    /// Capture and compare rendered form HTML (Tier 1 visual tests).
    Visual {
        #[command(subcommand)]
        command: VisualCommand,
    },
}

#[derive(Subcommand)]
enum VisualCommand {
    /// Run the visual form corpus and compare HTML against the goldens.
    Run {
        /// Visual form corpus directory (absolute, or relative to the workspace root).
        #[arg(long)]
        forms_dir: Option<PathBuf>,

        /// Visual golden file directory (absolute, or relative to the workspace root).
        #[arg(long)]
        golden_dir: Option<PathBuf>,

        /// Run only tests whose name contains this substring.
        #[arg(long)]
        test: Option<String>,

        /// Also fail when `TauriRenderer` and `HeadlessRenderer` HTML diverge.
        #[arg(long)]
        strict: bool,

        /// Capture screenshots and pixel-diff them (Tier 3). Opt-in: it needs
        /// `--features screenshot` and is slow. Tier 3 mismatches are advisory
        /// unless `--strict`.
        #[arg(long)]
        screenshot: bool,

        /// Chromium binary for `--screenshot` (else `$VB6_PLAYWRIGHT_CHROMIUM`,
        /// else the Playwright browser cache).
        #[arg(long)]
        chromium: Option<PathBuf>,

        /// Print every test result, not just failures.
        #[arg(long)]
        verbose: bool,
    },

    /// Write golden HTML files from the current rendered output.
    Update {
        /// Visual tests to update (by name; empty with `--all` updates everything).
        names: Vec<String>,

        /// Update every visual test.
        #[arg(long)]
        all: bool,

        /// Visual form corpus directory (absolute, or relative to the workspace root).
        #[arg(long)]
        forms_dir: Option<PathBuf>,

        /// Visual golden file directory (absolute, or relative to the workspace root).
        #[arg(long)]
        golden_dir: Option<PathBuf>,

        /// Also regenerate the golden screenshots (needs `--features
        /// screenshot`; Tier 3 goldens stay out of the default gate).
        #[arg(long)]
        screenshot: bool,

        /// Chromium binary for `--screenshot` (else `$VB6_PLAYWRIGHT_CHROMIUM`,
        /// else the Playwright browser cache).
        #[arg(long)]
        chromium: Option<PathBuf>,

        /// Import IDE screenshots captured on the Windows VM: every
        /// `<dir>/<test>.png` becomes a golden `ide.png`.
        #[arg(long)]
        ide_from: Option<PathBuf>,
    },

    /// List the available visual tests.
    List {
        /// Visual form corpus directory (absolute, or relative to the workspace root).
        #[arg(long)]
        forms_dir: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum GoldenEngine {
    Interpreter,
    Compiler,
    Vb6,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Run {
            suite,
            golden_dir,
            test,
            category,
            vb6,
            vb6_path,
            compiler,
            junit,
            verbose,
        } => {
            let workspace = workspace_root();
            let suite_dir = resolve(suite.as_deref(), &workspace, DEFAULT_SUITE_DIR);
            let golden_dir = resolve(golden_dir.as_deref(), &workspace, DEFAULT_GOLDEN_DIR);

            let tests = suite::discover(&suite_dir, test.as_deref(), category.as_deref())?;
            if tests.is_empty() {
                bail!("No tests found in {}", suite_dir.display());
            }

            let mut engines: Vec<Box<dyn Engine>> = vec![Box::new(InterpreterEngine)];
            if vb6 {
                let work_dir = workspace.join("target").join("harness-work");
                engines.push(Box::new(Vb6Engine::new(vb6_path, work_dir)));
            }
            if compiler {
                engines.push(Box::new(CompilerEngine));
            }

            let runner = Runner {
                engines,
                golden_dir,
                tolerance: DEFAULT_TOLERANCE,
            };
            let started = Instant::now();
            let outcomes = runner.run(&tests)?;
            let report = report::Report::new(outcomes, started.elapsed());

            println!("{}", report.summary());
            if verbose {
                for outcome in report.outcomes() {
                    println!("{}", report::render_outcome(outcome));
                }
            }
            let failures: Vec<_> = report.outcomes().iter().filter(|o| !o.passed()).collect();
            if !failures.is_empty() {
                eprintln!("{}", report::render_failures(&failures));
                if let Some(path) = junit {
                    report.write_junit(&path)?;
                }
                std::process::exit(1);
            }
            if let Some(path) = junit {
                report.write_junit(&path)?;
                println!("JUnit report: {}", path.display());
            }
        }
        Commands::UpdateGolden {
            suite,
            golden_dir,
            engine,
            vb6_path,
        } => {
            let workspace = workspace_root();
            let suite_dir = resolve(suite.as_deref(), &workspace, DEFAULT_SUITE_DIR);
            let golden_dir = resolve(golden_dir.as_deref(), &workspace, DEFAULT_GOLDEN_DIR);

            let tests = suite::discover(&suite_dir, None, None)?;
            if tests.is_empty() {
                bail!("No tests found in {}", suite_dir.display());
            }

            for test in &tests {
                let lines = match engine {
                    GoldenEngine::Interpreter => runner::capture_lines(&InterpreterEngine, test)?,
                    GoldenEngine::Compiler => {
                        bail!("The compiler engine is not implemented yet");
                    }
                    GoldenEngine::Vb6 => {
                        let work_dir = workspace.join("target").join("harness-work");
                        runner::capture_lines(&Vb6Engine::new(vb6_path.clone(), work_dir), test)?
                    }
                };
                golden::save(&golden_dir, &test.stem, &lines)?;
            }
            println!(
                "Updated {} golden file(s) in {}",
                tests.len(),
                golden_dir.display()
            );
        }
        Commands::Visual { command } => match command {
            VisualCommand::Run {
                forms_dir,
                golden_dir,
                test,
                strict,
                screenshot,
                chromium,
                verbose,
            } => {
                let workspace = workspace_root();
                let forms_dir = resolve(forms_dir.as_deref(), &workspace, DEFAULT_VISUAL_FORMS_DIR);
                let golden_dir =
                    resolve(golden_dir.as_deref(), &workspace, DEFAULT_VISUAL_GOLDEN_DIR);
                let results_dir = workspace.join("tests").join("visual").join("results");

                let tests = visual::discover(&forms_dir, test.as_deref())?;
                if tests.is_empty() {
                    bail!("No visual forms found in {}", forms_dir.display());
                }

                let started = Instant::now();
                let outcomes = visual::run_visual(&tests, &golden_dir, &results_dir)?;
                if verbose {
                    for outcome in &outcomes {
                        println!("{}", visual::render_outcome(outcome));
                    }
                }

                let failures: Vec<_> = outcomes
                    .iter()
                    .filter(|o| !o.passed() || (strict && o.parity_diverges()))
                    .collect();
                let passed = outcomes.len() - failures.len();
                println!(
                    "Visual tests: {} total, {} passed, {} failed ({:?})",
                    outcomes.len(),
                    passed,
                    failures.len(),
                    started.elapsed()
                );
                let mut exit_code = if failures.is_empty() {
                    0
                } else {
                    eprintln!("{}", visual::render_failures(&failures));
                    1
                };

                // The IDE ground truth needs no VM here: it compares committed
                // goldens, and the VM captures them once per form.
                let mut ide_comparisons = Vec::new();
                for test in &tests {
                    if let Some(outcome) = visual::screenshot::compare_ide_golden(
                        &test.stem,
                        &golden_dir,
                        &results_dir,
                    )? {
                        ide_comparisons.push(outcome);
                    }
                }
                for outcome in &ide_comparisons {
                    print!("{}", visual::screenshot::render_ide(outcome));
                }
                let missing_ide = visual::screenshot::missing_ide_goldens(&tests, &golden_dir);
                if !missing_ide.is_empty() {
                    println!(
                        "No golden IDE screenshot for {}; capture it on the Windows VM, then run \
                         `visual update --ide-from <dir>`",
                        missing_ide.join(", ")
                    );
                }
                let ide_offenders: Vec<_> = ide_comparisons
                    .iter()
                    .filter(|outcome| !outcome.tauri.matches_ide() || !outcome.wasm.matches_ide())
                    .collect();

                // Tier 3 is opt-in and permissive by design: pixel noise is
                // reported, and only `--strict` promotes it to a failure.
                if screenshot {
                    let started = Instant::now();
                    let tier3 = visual::screenshot::run_tier3(
                        &tests,
                        &golden_dir,
                        &results_dir,
                        chromium.as_deref(),
                    )?;
                    let offenders: Vec<_> = tier3
                        .iter()
                        .filter(|outcome| !outcome.within_tolerance())
                        .collect();
                    for outcome in &tier3 {
                        println!("{}", visual::screenshot::render_tier3(outcome));
                    }
                    println!(
                        "Tier 3 screenshots: {} test(s), {} above {:.0}% of pixels ({:?})",
                        tier3.len(),
                        offenders.len(),
                        visual::screenshot::PIXEL_MISMATCH_TOLERANCE * 100.0,
                        started.elapsed()
                    );
                    if !offenders.is_empty() {
                        let names: Vec<_> = offenders
                            .iter()
                            .map(|outcome| outcome.name.as_str())
                            .collect();
                        if strict {
                            eprintln!(
                                "Tier 3 pixel mismatch(es): {}; diff images under {}",
                                names.join(", "),
                                results_dir.display()
                            );
                            exit_code = 1;
                        } else {
                            eprintln!(
                                "Tier 3 pixel mismatch(es), advisory without --strict: {}",
                                names.join(", ")
                            );
                        }
                    }
                }

                // A ground-truth mismatch is a real signal, unlike Tier 3 noise:
                // the IDE comparison is deliberately loose, so exceeding the
                // budget with `--strict` set is worth failing on.
                if !ide_offenders.is_empty() {
                    let names: Vec<_> = ide_offenders
                        .iter()
                        .map(|outcome| outcome.stem.as_str())
                        .collect();
                    if strict {
                        eprintln!(
                            "IDE ground truth differs beyond {:.0}% of pixels for: {}; diff \
                             images under {}",
                            visual::screenshot::IDE_MISMATCH_TOLERANCE * 100.0,
                            names.join(", "),
                            results_dir.display()
                        );
                        exit_code = 1;
                    } else {
                        eprintln!(
                            "IDE ground truth differs (advisory without --strict): {}",
                            names.join(", ")
                        );
                    }
                }

                if exit_code != 0 {
                    std::process::exit(exit_code);
                }
            }
            VisualCommand::Update {
                names,
                all,
                forms_dir,
                golden_dir,
                screenshot,
                chromium,
                ide_from,
            } => {
                let workspace = workspace_root();
                let forms_dir = resolve(forms_dir.as_deref(), &workspace, DEFAULT_VISUAL_FORMS_DIR);
                let golden_dir =
                    resolve(golden_dir.as_deref(), &workspace, DEFAULT_VISUAL_GOLDEN_DIR);

                let tests = visual::discover(&forms_dir, None)?;
                if tests.is_empty() {
                    bail!("No visual forms found in {}", forms_dir.display());
                }
                let selected: Vec<_> = if all || names.is_empty() {
                    tests
                } else {
                    tests
                        .into_iter()
                        .filter(|t| names.iter().any(|name| t.stem.contains(name)))
                        .collect()
                };
                if selected.is_empty() {
                    bail!("No visual tests match {names:?}");
                }
                for test in &selected {
                    visual::update_visual(test, &golden_dir)?;
                }
                if screenshot {
                    visual::screenshot::update_tier3(&selected, &golden_dir, chromium.as_deref())?;
                }
                if let Some(captured) = &ide_from {
                    let imported = visual::screenshot::import_ide_goldens(captured, &golden_dir)?;
                    println!(
                        "Imported {} IDE screenshot(s) from {} into {}",
                        imported.len(),
                        captured.display(),
                        golden_dir.display()
                    );
                }
                println!(
                    "Updated {} visual golden file set(s) in {}",
                    selected.len(),
                    golden_dir.display()
                );
            }
            VisualCommand::List { forms_dir } => {
                let workspace = workspace_root();
                let forms_dir = resolve(forms_dir.as_deref(), &workspace, DEFAULT_VISUAL_FORMS_DIR);
                let tests = visual::discover(&forms_dir, None)?;
                for test in &tests {
                    println!("{}", test.stem);
                }
            }
        },
    }
    Ok(())
}

/// The workspace root: the ancestor of the harness crate that contains the
/// root `Cargo.toml` and this crate. Overridable via `VB6_WORKSPACE_ROOT`.
fn workspace_root() -> PathBuf {
    if let Ok(root) = std::env::var("VB6_WORKSPACE_ROOT") {
        return PathBuf::from(root);
    }
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .ancestors()
        .find(|dir| {
            dir.join("Cargo.toml").is_file() && dir.join("projects").join("vb6harness").is_dir()
        })
        .map(Path::to_path_buf)
        .unwrap_or_else(|| manifest.to_path_buf())
}

/// Resolve a path: absolute paths are used as-is, relative paths are resolved
/// against the workspace root, and absent paths fall back to `default_rel`.
fn resolve(path: Option<&Path>, workspace: &Path, default_rel: &str) -> PathBuf {
    match path {
        Some(path) if path.is_absolute() => path.to_path_buf(),
        Some(path) => workspace.join(path),
        None => workspace.join(default_rel),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use runner::Runner;

    /// The committed golden files must match the interpreter's current output.
    /// This is the harness's CI gate: `cargo test --workspace` exercises it.
    #[test]
    fn golden_suite_matches_interpreter() {
        let workspace = workspace_root();
        let suite_dir = workspace.join(DEFAULT_SUITE_DIR);
        let golden_dir = workspace.join(DEFAULT_GOLDEN_DIR);

        let tests = suite::discover(&suite_dir, None, None).expect("discover tests");
        assert!(
            !tests.is_empty(),
            "no tests discovered in {}",
            suite_dir.display()
        );

        let runner = Runner {
            engines: vec![Box::new(InterpreterEngine)],
            golden_dir,
            tolerance: DEFAULT_TOLERANCE,
        };
        let outcomes = runner.run(&tests).expect("run suite");
        let failures: Vec<_> = outcomes.iter().filter(|o| !o.passed()).collect();
        assert!(
            failures.is_empty(),
            "{} golden test(s) failed:\n{}",
            failures.len(),
            report::render_failures(&failures)
        );
    }

    /// The committed visual goldens must match the current rendered HTML for
    /// both host renderers. The CI counterpart of
    /// `golden_suite_matches_interpreter` for the visual tier.
    #[test]
    fn visual_golden_matches_forms() {
        let workspace = workspace_root();
        let forms_dir = workspace.join(DEFAULT_VISUAL_FORMS_DIR);
        let golden_dir = workspace.join(DEFAULT_VISUAL_GOLDEN_DIR);
        let results_dir = workspace.join("target").join("visual-results");

        let tests = visual::discover(&forms_dir, None).expect("discover visual forms");
        assert!(
            !tests.is_empty(),
            "no visual forms discovered in {}",
            forms_dir.display()
        );

        let outcomes = visual::run_visual(&tests, &golden_dir, &results_dir).expect("run visual");
        let failures: Vec<_> = outcomes.iter().filter(|o| !o.passed()).collect();
        assert!(
            failures.is_empty(),
            "{} visual test(s) failed:\n{}",
            failures.len(),
            visual::render_failures(&failures)
        );
    }
}
