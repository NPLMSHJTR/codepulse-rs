//! Multi-Threaded Polyglot CLI for `codepulse-rs`.

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Instant;

use codepulse::analyzer::{aggregate_report, analyze_source, FileMetrics};
use codepulse::lang::detect_language;
use codepulse::report::{format_json, format_markdown, format_table, render_svg_badge};

const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "dist",
    "build",
    ".next",
    ".venv",
    "venv",
    "__pycache__",
    "vendor",
];

const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Copy, Clone, PartialEq, Eq)]
enum OutputFormat {
    Table,
    Json,
    Markdown,
}

fn print_help() {
    println!(
        "codepulse-rs v1.0.0 — Blazing-Fast Zero-Dependency Polyglot Codebase Analyzer\n\n\
         USAGE:\n  codepulse [PATH] [OPTIONS]\n\n\
         OPTIONS:\n  \
           --format <table|json|markdown>  Output format (default: table)\n  \
           --hotspots <N>                  Number of top complexity hotspots (default: 10)\n  \
           --debt                          Print all TODO/FIXME/HACK/BUG tech-debt markers\n  \
           --max-complexity <N>            CI quality gate: exit 1 if any file CC > N\n  \
           --badge <out.svg>               Generate shields.io-style LOC & Grade SVG badge\n  \
           --output <PATH>                 Write report output to file\n  \
           --threads <N>                   Worker threads (default: all logical cores)\n  \
           --smoke-test                    Self-analyze crate & verify SVG/JSON generation\n  \
           --help                          Print this help message"
    );
}

fn collect_files(root: &Path, out: &mut Vec<PathBuf>) {
    if root.is_file() {
        out.push(root.to_path_buf());
        return;
    }
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let skip = path
                .file_name()
                .and_then(OsStr::to_str)
                .is_some_and(|name| SKIP_DIRS.contains(&name));
            if skip {
                continue;
            }
            collect_files(&path, out);
        } else if path.is_file()
            && entry
                .metadata()
                .is_ok_and(|meta| meta.len() <= MAX_FILE_BYTES)
            && path.to_str().is_some_and(|s| detect_language(s).is_some())
        {
            out.push(path);
        }
    }
}

fn main() -> ExitCode {
    let mut target = PathBuf::from(".");
    let mut format = OutputFormat::Table;
    let mut hotspots: usize = 10;
    let mut show_debt = false;
    let mut max_cc_gate: Option<usize> = None;
    let mut badge_path: Option<PathBuf> = None;
    let mut output_path: Option<PathBuf> = None;
    let mut threads = thread::available_parallelism()
        .map(NonZeroUsize::get)
        .unwrap_or(1);
    let mut smoke_test = false;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                print_help();
                return ExitCode::SUCCESS;
            }
            "--smoke-test" => smoke_test = true,
            "--debt" => show_debt = true,
            "--format" | "-f" => {
                let Some(v) = args.next() else {
                    eprintln!("error: missing --format value");
                    return ExitCode::FAILURE;
                };
                format = match v.as_str() {
                    "table" => OutputFormat::Table,
                    "json" => OutputFormat::Json,
                    "markdown" | "md" => OutputFormat::Markdown,
                    _ => {
                        eprintln!("error: invalid format `{v}`");
                        return ExitCode::FAILURE;
                    }
                };
            }
            "--hotspots" => {
                let Some(v) = args.next().and_then(|s| s.parse().ok()) else {
                    eprintln!("error: invalid --hotspots");
                    return ExitCode::FAILURE;
                };
                hotspots = v;
            }
            "--max-complexity" => {
                let Some(v) = args.next().and_then(|s| s.parse().ok()) else {
                    eprintln!("error: invalid --max-complexity");
                    return ExitCode::FAILURE;
                };
                max_cc_gate = Some(v);
            }
            "--badge" => {
                let Some(v) = args.next() else {
                    eprintln!("error: missing --badge path");
                    return ExitCode::FAILURE;
                };
                badge_path = Some(PathBuf::from(v));
            }
            "--output" | "-o" => {
                let Some(v) = args.next() else {
                    eprintln!("error: missing --output path");
                    return ExitCode::FAILURE;
                };
                output_path = Some(PathBuf::from(v));
            }
            "--threads" | "-j" => {
                let Some(v) = args.next().and_then(|s| s.parse::<usize>().ok()) else {
                    eprintln!("error: invalid --threads");
                    return ExitCode::FAILURE;
                };
                threads = v.max(1);
            }
            other if !other.starts_with('-') => target = PathBuf::from(other),
            other => {
                eprintln!("error: unknown argument `{other}`");
                return ExitCode::FAILURE;
            }
        }
    }

    let t0 = Instant::now();
    let mut files = Vec::new();
    collect_files(&target, &mut files);
    files.sort();

    let next_idx = AtomicUsize::new(0);
    let results: Mutex<Vec<FileMetrics>> = Mutex::new(Vec::with_capacity(files.len()));
    let worker_count = threads.clamp(1, files.len().max(1));

    thread::scope(|scope| {
        for _ in 0..worker_count {
            scope.spawn(|| {
                let mut local = Vec::new();
                loop {
                    let i = next_idx.fetch_add(1, Ordering::Relaxed);
                    if i >= files.len() {
                        break;
                    }
                    let path = &files[i];
                    let Ok(text) = fs::read_to_string(path) else {
                        continue;
                    };
                    let label = path.display().to_string();
                    if let Some(m) = analyze_source(&label, &text) {
                        local.push(m);
                    }
                }
                if local.is_empty() {
                    return;
                }
                if let Ok(mut guard) = results.lock() {
                    guard.extend(local);
                }
            });
        }
    });

    let metrics = results.into_inner().unwrap_or_default();
    let report = aggregate_report(metrics, hotspots);
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;

    if smoke_test {
        let svg = render_svg_badge(&report);
        println!(
            "[OK] codepulse analyzed {} files ({} LOC, {} languages, max CC={}, Grade {}) in {elapsed_ms:.2}ms (SVG {} bytes)",
            report.total_files,
            report.total_code,
            report.languages.len(),
            report.max_complexity,
            report.overall_grade,
            svg.len()
        );
        return if report.total_files > 0 && svg.starts_with("<svg ") {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }

    if let Some(svg_path) = badge_path {
        let svg = render_svg_badge(&report);
        if let Err(e) = fs::write(&svg_path, svg) {
            eprintln!("error writing badge {}: {e}", svg_path.display());
            return ExitCode::FAILURE;
        }
    }

    let rendered = match format {
        OutputFormat::Table => format_table(&report, elapsed_ms, show_debt),
        OutputFormat::Json => format_json(&report, elapsed_ms),
        OutputFormat::Markdown => format_markdown(&report),
    };

    if let Some(out_path) = output_path {
        if let Err(e) = fs::write(&out_path, rendered) {
            eprintln!("error writing {}: {e}", out_path.display());
            return ExitCode::FAILURE;
        }
    } else {
        print!("{rendered}");
    }

    if max_cc_gate.is_some_and(|limit| report.max_complexity > limit) {
        eprintln!(
            "codepulse gate failed: max complexity {} exceeds limit {}",
            report.max_complexity,
            max_cc_gate.unwrap_or(0)
        );
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
