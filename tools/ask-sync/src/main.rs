//! Command-line interface for `ask-sync`.

use ask_sync::{check, status, today_utc, Manifest};
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Track the Chinese source of the FreeBSD Ask English edition.
#[derive(Debug, Parser)]
#[command(name = "ask-sync", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Compare the source tree with the manifest.
    Status {
        /// Checkout of the Chinese source repository.
        #[arg(long)]
        source: PathBuf,
        /// Root of the English edition.
        #[arg(long, default_value = ".")]
        target: PathBuf,
        /// Manifest path.
        #[arg(long, default_value = ".github/translation-manifest.json")]
        manifest: PathBuf,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
        /// Also report lines that still contain CJK characters.
        #[arg(long)]
        cjk: bool,
        /// Verify that each article's first heading matches SUMMARY.md.
        #[arg(long)]
        h1: bool,
    },
    /// Rebuild the manifest from the current source tree.
    Manifest {
        /// Checkout of the Chinese source repository.
        #[arg(long)]
        source: PathBuf,
        /// Root of the English edition.
        #[arg(long, default_value = ".")]
        target: PathBuf,
        /// Manifest path.
        #[arg(long, default_value = ".github/translation-manifest.json")]
        manifest: PathBuf,
        /// Source repository name recorded in the manifest.
        #[arg(long, default_value = "FreeBSD-Ask/FreeBSD-Ask")]
        repo: String,
        /// Source commit; detected from git when omitted.
        #[arg(long)]
        commit: Option<String>,
        /// Synchronisation date; defaults to today (UTC).
        #[arg(long)]
        synced_at: Option<String>,
        /// Only (re)record files under these path prefixes; keep the rest of the manifest.
        #[arg(long = "only", value_name = "PREFIX")]
        only: Vec<String>,
    },
    /// Verify that the manifest and the working tree agree.
    Check {
        /// Checkout of the Chinese source repository.
        #[arg(long)]
        source: PathBuf,
        /// Root of the English edition.
        #[arg(long, default_value = ".")]
        target: PathBuf,
        /// Manifest path.
        #[arg(long, default_value = ".github/translation-manifest.json")]
        manifest: PathBuf,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
        /// Also report lines that still contain CJK characters.
        #[arg(long)]
        cjk: bool,
        /// Verify that each article's first heading matches SUMMARY.md.
        #[arg(long)]
        h1: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Status {
            source,
            target,
            manifest,
            json,
            cjk,
            h1,
        } => run_status(&source, &target, &manifest, json, cjk, h1),
        Command::Manifest {
            source,
            target,
            manifest,
            repo,
            commit,
            synced_at,
            only,
        } => run_manifest(&source, &target, &manifest, &repo, commit, synced_at, only),
        Command::Check {
            source,
            target,
            manifest,
            json,
            cjk,
            h1,
        } => run_check(&source, &target, &manifest, json, cjk, h1),
    };

    match result {
        Ok(clean) => {
            if clean {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(err) => {
            eprintln!("ask-sync: {err}");
            ExitCode::from(2)
        }
    }
}

fn run_status(
    source: &Path,
    target: &Path,
    manifest_path: &Path,
    json: bool,
    cjk: bool,
    h1: bool,
) -> Result<bool, ask_sync::SyncError> {
    let manifest = Manifest::load(manifest_path)?;
    let status = status(source, target, &manifest, cjk, h1)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&status)?);
    } else {
        print_status(&manifest, &status);
    }
    Ok(status.is_clean())
}

fn run_check(
    source: &Path,
    target: &Path,
    manifest_path: &Path,
    json: bool,
    cjk: bool,
    h1: bool,
) -> Result<bool, ask_sync::SyncError> {
    let manifest = Manifest::load(manifest_path)?;
    let status = check(source, target, &manifest, cjk, h1)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&status)?);
    } else {
        print_status(&manifest, &status);
    }
    Ok(status.is_clean())
}

fn run_manifest(
    source: &Path,
    target: &Path,
    manifest_path: &Path,
    repo: &str,
    commit: Option<String>,
    synced_at: Option<String>,
    only: Vec<String>,
) -> Result<bool, ask_sync::SyncError> {
    let existing = Manifest::load(manifest_path).ok();
    let commit = commit
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            let detected = detect_commit(source);
            if detected == "unknown" {
                existing.as_ref().map(|manifest| manifest.source.commit.clone())
            } else {
                Some(detected)
            }
        })
        .unwrap_or_else(|| "unknown".to_owned());
    let synced_at = synced_at.unwrap_or_else(today_utc);
    let manifest = ask_sync::update_manifest(
        source,
        target,
        existing.as_ref(),
        &only,
        repo,
        &commit,
        &synced_at,
    )?;
    manifest.save(manifest_path)?;
    println!(
        "Wrote {} entries to {} ({} @ {})",
        manifest.files.len(),
        manifest_path.display(),
        manifest.source.repo,
        manifest.source.commit
    );
    Ok(true)
}

fn detect_commit(source: &Path) -> String {
    std::process::Command::new("git")
        .arg("-C")
        .arg(source)
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|commit| !commit.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

fn print_status(manifest: &Manifest, status: &ask_sync::Status) {
    println!(
        "Source: {} @ {} (synced {})",
        manifest.source.repo, manifest.source.commit, manifest.source.synced_at
    );
    print_list("Changed", &status.changed);
    print_list("Added upstream", &status.added);
    print_list("Removed upstream", &status.removed);
    print_list("Missing targets", &status.missing_targets);
    print_list("Untracked targets", &status.untracked_targets);
    print_list("Heading mismatches", &status.h1_mismatches);
    print_list("Heading files missing", &status.h1_missing);
    if !status.cjk.is_empty() {
        println!("CJK residue:");
        for (path, count) in &status.cjk {
            println!("  {path} ({count} lines)");
        }
    }
    if status.is_clean() {
        println!("OK: source and manifest agree.");
    }
}

fn print_list(label: &str, items: &[String]) {
    println!("{label}: {}", items.len());
    for item in items {
        println!("  {item}");
    }
}
