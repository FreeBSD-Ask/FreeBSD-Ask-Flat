//! Source tracking for the FreeBSD Ask English edition.
//!
//! The English edition mirrors the Chinese source repository file for file.
//! This crate keeps a manifest that records, for every translated file, the
//! SHA-256 of the Chinese source it was translated from. Comparing the
//! manifest with a fresh checkout of the source tells maintainers exactly
//! which chapters need another translation pass.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use walkdir::WalkDir;

/// Current manifest schema version.
pub const SCHEMA_VERSION: u32 = 1;

/// Directories that never contain translatable book content.
const SKIP_DIRS: &[&str] = &[
    ".git",
    ".github",
    ".gitbook",
    ".work",
    "node_modules",
    "script",
    "scripts",
    "target",
    "public",
];

/// Errors returned by this crate.
#[derive(Debug)]
pub enum SyncError {
    /// Filesystem error.
    Io(io::Error),
    /// JSON error.
    Json(serde_json::Error),
    /// Directory walk error.
    Walk(walkdir::Error),
    /// A path could not be represented as UTF-8.
    Path(PathBuf),
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::Json(err) => write!(f, "JSON error: {err}"),
            Self::Walk(err) => write!(f, "directory walk error: {err}"),
            Self::Path(path) => write!(f, "path is not valid UTF-8: {}", path.display()),
        }
    }
}

impl Error for SyncError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::Json(err) => Some(err),
            Self::Walk(err) => Some(err),
            Self::Path(_) => None,
        }
    }
}

impl From<io::Error> for SyncError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<serde_json::Error> for SyncError {
    fn from(err: serde_json::Error) -> Self {
        Self::Json(err)
    }
}

impl From<walkdir::Error> for SyncError {
    fn from(err: walkdir::Error) -> Self {
        Self::Walk(err)
    }
}

/// Where the English edition was synchronised from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceInfo {
    /// Source repository, for example `FreeBSD-Ask/FreeBSD-Ask`.
    pub repo: String,
    /// Source commit that the current manifest corresponds to.
    pub commit: String,
    /// Date of the last synchronisation, in `YYYY-MM-DD` form.
    pub synced_at: String,
}

/// One translated file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    /// Path in the source repository.
    pub source: String,
    /// Path in this repository.
    pub target: String,
    /// SHA-256 of the source file.
    pub sha256: String,
}

/// The translation manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// Schema version.
    pub schema_version: u32,
    /// Source information.
    pub source: SourceInfo,
    /// Translated files, keyed by source path.
    #[serde(default)]
    pub files: BTreeMap<String, FileEntry>,
}

impl Manifest {
    /// Load a manifest from disk.
    pub fn load(path: &Path) -> Result<Self, SyncError> {
        let bytes = fs::read(path)?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// Save the manifest to disk, with deterministic ordering and a trailing newline.
    pub fn save(&self, path: &Path) -> Result<(), SyncError> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let mut json = serde_json::to_string_pretty(self)?;
        json.push('\n');
        fs::write(path, json)?;
        Ok(())
    }
}

/// Differences between the source tree and the manifest.
#[derive(Debug, Default, Clone, Serialize)]
pub struct Status {
    /// Translated files whose source changed since the last synchronisation.
    pub changed: Vec<String>,
    /// Source files that have no manifest entry yet.
    pub added: Vec<String>,
    /// Manifest entries whose source file no longer exists.
    pub removed: Vec<String>,
    /// Manifest entries whose English target is missing.
    pub missing_targets: Vec<String>,
    /// English targets that the manifest does not know about.
    pub untracked_targets: Vec<String>,
    /// Number of lines containing CJK characters, per English target.
    pub cjk: BTreeMap<String, usize>,
    /// First-heading mismatches against SUMMARY.md.
    pub h1_mismatches: Vec<String>,
    /// Manifest entries whose English file could not be read.
    pub h1_missing: Vec<String>,
}

impl Status {
    /// True when the source tree and the manifest agree.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.changed.is_empty()
            && self.added.is_empty()
            && self.removed.is_empty()
            && self.missing_targets.is_empty()
            && self.untracked_targets.is_empty()
            && self.h1_mismatches.is_empty()
            && self.h1_missing.is_empty()
    }
}

/// Return today's date in UTC as `YYYY-MM-DD`.
#[must_use]
pub fn today_utc() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    let days = i64::try_from(seconds / 86_400).unwrap_or(0);
    civil_from_days(days)
}

/// Convert days since the Unix epoch to a `YYYY-MM-DD` date.
#[must_use]
pub fn civil_from_days(days: i64) -> String {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    format!("{year:04}-{month:02}-{day:02}")
}

/// Compute the SHA-256 of a file and return it as lowercase hexadecimal.
pub fn sha256_file(path: &Path) -> Result<String, SyncError> {
    let bytes = fs::read(path)?;
    let digest = Sha256::digest(&bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    Ok(hex)
}

/// Collect every Markdown file under `root`, keyed by its `/`-separated relative path.
pub fn collect_markdown(root: &Path) -> Result<BTreeMap<String, PathBuf>, SyncError> {
    let mut files = BTreeMap::new();
    let walker = WalkDir::new(root).into_iter().filter_entry(|entry| {
        if entry.path() == root {
            return true;
        }
        if entry.file_type().is_dir() {
            let name = entry.file_name().to_string_lossy();
            !SKIP_DIRS.contains(&name.as_ref())
        } else {
            true
        }
    });

    for entry in walker {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }
        if entry.path().extension().and_then(|ext| ext.to_str()) != Some("md") {
            continue;
        }
        let relative = entry
            .path()
            .strip_prefix(root)
            .map_err(|_| SyncError::Path(entry.path().to_path_buf()))?
            .to_string_lossy()
            .replace('\\', "/");
        files.insert(relative, entry.path().to_path_buf());
    }
    Ok(files)
}

/// Count lines that contain a CJK Unified Ideograph.
#[must_use]
pub fn count_cjk_lines(text: &str) -> usize {
    text.lines()
        .filter(|line| line.chars().any(is_cjk))
        .count()
}

fn is_cjk(ch: char) -> bool {
    matches!(ch as u32, 0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0xF900..=0xFAFF)
}

/// Extract `(title, path)` pairs from a GitBook `SUMMARY.md` file.
pub fn parse_summary(text: &str) -> Vec<(String, String)> {
    let mut entries = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with("* [") {
            continue;
        }
        let Some(open) = line.find('[') else {
            continue;
        };
        let Some(close) = line.find(']') else {
            continue;
        };
        let Some(link) = line.find("](") else {
            continue;
        };
        let title = line[open + 1..close].trim().to_owned();
        let rest = &line[link + 2..];
        let Some(end) = rest.find(')') else {
            continue;
        };
        let path = rest[..end].trim().to_owned();
        if path.ends_with(".md") {
            entries.push((title, path));
        }
    }
    entries
}

/// Check that every translated article's first heading matches its SUMMARY.md entry.
///
/// Returns a list of mismatch descriptions and a list of missing files.
pub fn check_headings(
    target_root: &Path,
    manifest: &Manifest,
) -> Result<(Vec<String>, Vec<String>), SyncError> {
    let summary_path = target_root.join("SUMMARY.md");
    let text = fs::read_to_string(&summary_path)?;
    let mut mismatches = Vec::new();
    let mut missing = Vec::new();

    for (title, path) in parse_summary(&text) {
        if !manifest.files.contains_key(&path) {
            continue;
        }
        let file = target_root.join(&path);
        let first = match fs::read_to_string(&file) {
            Ok(content) => content
                .lines()
                .next()
                .unwrap_or("")
                .trim_start_matches('#')
                .trim()
                .to_owned(),
            Err(_) => {
                missing.push(path.clone());
                continue;
            }
        };
        if first != title {
            mismatches.push(format!("{path}: expected {title:?}, found {first:?}"));
        }
    }
    Ok((mismatches, missing))
}

/// Compare the source tree with the manifest.
pub fn status(
    source_root: &Path,
    target_root: &Path,
    manifest: &Manifest,
    check_cjk: bool,
    check_h1: bool,
) -> Result<Status, SyncError> {
    let current = collect_markdown(source_root)?;
    let mut status = Status::default();

    for (relative, path) in &current {
        match manifest.files.get(relative) {
            Some(entry) => {
                if sha256_file(path)? != entry.sha256 {
                    status.changed.push(relative.clone());
                }
            }
            None => status.added.push(relative.clone()),
        }
    }

    let mut missing = BTreeSet::new();
    for (relative, entry) in &manifest.files {
        if !current.contains_key(relative) {
            status.removed.push(relative.clone());
        }
        if !target_root.join(&entry.target).exists() {
            missing.insert(relative.clone());
        }
    }
    status.missing_targets = missing.into_iter().collect();

    let targets = collect_markdown(target_root)?;
    for relative in targets.keys() {
        if !manifest.files.contains_key(relative) {
            status.untracked_targets.push(relative.clone());
        }
    }

    if check_cjk {
        let untracked: BTreeSet<&String> = status.untracked_targets.iter().collect();
        for relative in targets.keys() {
            if untracked.contains(relative) {
                continue;
            }
            if let Ok(text) = fs::read_to_string(target_root.join(relative)) {
                let count = count_cjk_lines(&text);
                if count > 0 {
                    status.cjk.insert(relative.clone(), count);
                }
            }
        }
    }

    if check_h1 {
        let (mismatches, missing) = check_headings(target_root, manifest)?;
        status.h1_mismatches = mismatches;
        status.h1_missing = missing;
    }

    Ok(status)
}

/// Build a manifest from the source tree, recording only files whose English target exists.
pub fn build_manifest(
    source_root: &Path,
    target_root: &Path,
    repo: &str,
    commit: &str,
    synced_at: &str,
) -> Result<Manifest, SyncError> {
    update_manifest(
        source_root,
        target_root,
        None,
        &[],
        repo,
        commit,
        synced_at,
    )
}

/// Update the manifest incrementally.
///
/// When `only` is non-empty, only source files whose relative path starts with
/// one of the given prefixes are (re)recorded; existing entries are preserved.
pub fn update_manifest(
    source_root: &Path,
    target_root: &Path,
    existing: Option<&Manifest>,
    only: &[String],
    repo: &str,
    commit: &str,
    synced_at: &str,
) -> Result<Manifest, SyncError> {
    let current = collect_markdown(source_root)?;
    let mut files = existing.map_or_else(BTreeMap::new, |manifest| manifest.files.clone());

    for (relative, path) in current {
        if !only.is_empty() && !only.iter().any(|prefix| relative.starts_with(prefix)) {
            continue;
        }
        if !target_root.join(&relative).exists() {
            continue;
        }
        files.insert(
            relative.clone(),
            FileEntry {
                source: relative.clone(),
                target: relative,
                sha256: sha256_file(&path)?,
            },
        );
    }

    Ok(Manifest {
        schema_version: SCHEMA_VERSION,
        source: SourceInfo {
            repo: repo.to_owned(),
            commit: commit.to_owned(),
            synced_at: synced_at.to_owned(),
        },
        files,
    })
}

/// Verify that the manifest and the working tree agree structurally.
pub fn check(
    source_root: &Path,
    target_root: &Path,
    manifest: &Manifest,
    check_cjk: bool,
    check_h1: bool,
) -> Result<Status, SyncError> {
    status(source_root, target_root, manifest, check_cjk, check_h1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write(path: &Path, contents: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, contents).unwrap();
    }

    #[test]
    fn civil_epoch() {
        assert_eq!(civil_from_days(0), "1970-01-01");
        assert_eq!(civil_from_days(19_000), "2022-01-08");
    }

    #[test]
    fn sha256_known_value() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        fs::write(&path, b"abc").unwrap();
        assert_eq!(
            sha256_file(&path).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn collect_skips_internal_directories() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(&root.join("a.md"), "# A\n");
        write(&root.join("chapter/b.md"), "# B\n");
        write(&root.join(".git/c.md"), "# C\n");
        write(&root.join(".github/d.md"), "# D\n");
        write(&root.join(".work/e.md"), "# E\n");
        write(&root.join("chapter/pic.png"), "png");

        let files = collect_markdown(root).unwrap();
        assert_eq!(files.keys().cloned().collect::<Vec<_>>(), vec!["a.md", "chapter/b.md"]);
    }

    #[test]
    fn status_reports_changes() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source");
        let target = dir.path().join("target");
        write(&source.join("a.md"), "one\n");
        write(&source.join("b.md"), "two\n");
        write(&target.join("a.md"), "one\n");
        write(&target.join("b.md"), "two\n");

        let manifest = build_manifest(&source, &target, "repo", "commit", "2026-12-18").unwrap();
        assert_eq!(manifest.files.len(), 2);
        assert!(status(&source, &target, &manifest, false, false).unwrap().is_clean());

        write(&source.join("a.md"), "one changed\n");
        let changed = status(&source, &target, &manifest, false, false).unwrap();
        assert_eq!(changed.changed, vec!["a.md"]);
        assert!(!changed.is_clean());

        write(&source.join("c.md"), "three\n");
        let added = status(&source, &target, &manifest, false, false).unwrap();
        assert_eq!(added.added, vec!["c.md"]);

        fs::remove_file(source.join("b.md")).unwrap();
        let removed = status(&source, &target, &manifest, false, false).unwrap();
        assert_eq!(removed.removed, vec!["b.md"]);
    }

    #[test]
    fn status_detects_missing_and_untracked_targets() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source");
        let target = dir.path().join("target");
        write(&source.join("a.md"), "one\n");
        write(&target.join("a.md"), "one\n");

        let manifest = build_manifest(&source, &target, "repo", "commit", "2026-12-18").unwrap();
        fs::remove_file(target.join("a.md")).unwrap();
        let report = status(&source, &target, &manifest, false, false).unwrap();
        assert_eq!(report.missing_targets, vec!["a.md"]);

        write(&target.join("stale.md"), "old\n");
        let report = status(&source, &target, &manifest, false, false).unwrap();
        assert_eq!(report.untracked_targets, vec!["stale.md"]);
    }

    #[test]
    fn cjk_detection() {
        assert_eq!(count_cjk_lines("hello\n世界\nmixed 世界 text\n"), 2);
        assert_eq!(count_cjk_lines("plain English\n"), 0);
    }

    #[test]
    fn parses_summary_entries() {
        let text = "# Table of contents\n\n* [FreeBSD Ask](README.md)\n* [1.1 What Is UNIX?](di-1/a.md)\n";
        let entries = parse_summary(text);
        assert_eq!(
            entries,
            vec![
                ("FreeBSD Ask".to_owned(), "README.md".to_owned()),
                ("1.1 What Is UNIX?".to_owned(), "di-1/a.md".to_owned()),
            ]
        );
    }

    #[test]
    fn detects_heading_mismatches() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path();
        write(
            &target.join("SUMMARY.md"),
            "# Table of contents\n\n* [1.1 What Is UNIX?](a.md)\n",
        );
        write(&target.join("a.md"), "# 1.1 What Is UNIX?\n\nBody.\n");

        let manifest = Manifest {
            schema_version: SCHEMA_VERSION,
            source: SourceInfo {
                repo: "repo".to_owned(),
                commit: "commit".to_owned(),
                synced_at: "2026-12-18".to_owned(),
            },
            files: BTreeMap::from([(
                "a.md".to_owned(),
                FileEntry {
                    source: "a.md".to_owned(),
                    target: "a.md".to_owned(),
                    sha256: "0".repeat(64),
                },
            )]),
        };

        let (mismatches, missing) = check_headings(target, &manifest).unwrap();
        assert!(mismatches.is_empty());
        assert!(missing.is_empty());

        write(&target.join("a.md"), "# What Is UNIX?\n\nBody.\n");
        let (mismatches, _) = check_headings(target, &manifest).unwrap();
        assert_eq!(mismatches.len(), 1);
    }
}
