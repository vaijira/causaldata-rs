//! Syncs `data/` and regenerates `src/datasets/*.rs` from upstream metadata.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::python::{DataKind, DatasetMeta};

/// Per-dataset post-processing functions hand-written in `src/transforms.rs`.
fn transform_for(module: &str) -> Option<&'static str> {
    match module {
        "Mroz" => Some("mroz"),
        "organ_donations" => Some("organ_donations"),
        _ => None,
    }
}

/// Map upstream Python module name -> Rust module name (only `Mroz` differs).
pub fn rust_name(module: &str) -> String {
    module.to_ascii_lowercase()
}

/// Summary of what a sync run wrote or detected.
#[derive(Debug, Default)]
pub struct SyncReport {
    pub datasets_count: usize,
    pub data_files_updated: usize,
    pub data_files_removed: usize,
    pub rust_files_updated: usize,
    pub rust_files_removed: usize,
    pub drift: Vec<String>,
}

/// Synchronize `data/` and `src/datasets/` from `python_pkg_dir` + `datasets`.
///
/// When `check_only` is true, no files are modified and any differences are
/// recorded in [`SyncReport::drift`].
pub fn sync_crate(
    workspace_root: &Path,
    python_pkg_dir: &Path,
    datasets: &[DatasetMeta],
    check_only: bool,
) -> Result<SyncReport, String> {
    let mut report = SyncReport {
        datasets_count: datasets.len(),
        ..Default::default()
    };

    let data_root = workspace_root.join("data");
    let src_datasets_root = workspace_root.join("src").join("datasets");

    sync_data_files(
        &data_root,
        python_pkg_dir,
        datasets,
        check_only,
        &mut report,
    )?;
    sync_rust_modules(&src_datasets_root, datasets, check_only, &mut report)?;

    if !check_only {
        let status = Command::new("cargo")
            .current_dir(workspace_root)
            .args(["fmt"])
            .status()
            .map_err(|e| format!("failed to run `cargo fmt`: {e}"))?;
        if !status.success() {
            return Err("`cargo fmt` exited with a non-zero status".into());
        }
    }

    Ok(report)
}

fn sync_data_files(
    data_root: &Path,
    python_pkg_dir: &Path,
    datasets: &[DatasetMeta],
    check_only: bool,
    report: &mut SyncReport,
) -> Result<(), String> {
    let mut expected_dirs: BTreeSet<String> = BTreeSet::new();
    let mut expected_files: BTreeSet<(String, String)> = BTreeSet::new();

    for meta in datasets {
        expected_dirs.insert(meta.module.clone());
        expected_files.insert((meta.module.clone(), meta.file.clone()));

        let src_path = python_pkg_dir.join(&meta.module).join(&meta.file);
        let dst_path = data_root.join(&meta.module).join(&meta.file);
        let bytes = fs::read(&src_path)
            .map_err(|e| format!("failed to read {}: {e}", src_path.display()))?;

        let existing = fs::read(&dst_path).ok();
        if existing.as_deref() != Some(bytes.as_slice()) {
            if check_only {
                report.drift.push(format!(
                    "data/{}/{} differs or is missing",
                    meta.module, meta.file
                ));
            } else {
                if let Some(parent) = dst_path.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
                }
                fs::write(&dst_path, &bytes)
                    .map_err(|e| format!("failed to write {}: {e}", dst_path.display()))?;
                report.data_files_updated += 1;
            }
        }
    }

    // Remove stale directories or extra files inside `data/`.
    if data_root.is_dir() {
        for entry in fs::read_dir(data_root)
            .map_err(|e| format!("failed to read {}: {e}", data_root.display()))?
        {
            let entry = entry.map_err(|e| format!("failed to read entry: {e}"))?;
            let path = entry.path();
            let dir_name = entry.file_name().to_string_lossy().into_owned();
            if !path.is_dir() || !expected_dirs.contains(&dir_name) {
                if check_only {
                    report
                        .drift
                        .push(format!("stale entry in data/: {dir_name}"));
                } else {
                    if path.is_dir() {
                        fs::remove_dir_all(&path)
                            .map_err(|e| format!("failed to remove {}: {e}", path.display()))?;
                    } else {
                        fs::remove_file(&path)
                            .map_err(|e| format!("failed to remove {}: {e}", path.display()))?;
                    }
                    report.data_files_removed += 1;
                }
                continue;
            }

            for file_entry in fs::read_dir(&path)
                .map_err(|e| format!("failed to read {}: {e}", path.display()))?
            {
                let file_entry = file_entry.map_err(|e| format!("failed to read entry: {e}"))?;
                let file_path = file_entry.path();
                let file_name = file_entry.file_name().to_string_lossy().into_owned();
                if !expected_files.contains(&(dir_name.clone(), file_name.clone())) {
                    if check_only {
                        report
                            .drift
                            .push(format!("stale file in data/{dir_name}/{file_name}"));
                    } else {
                        if file_path.is_dir() {
                            fs::remove_dir_all(&file_path).map_err(|e| {
                                format!("failed to remove {}: {e}", file_path.display())
                            })?;
                        } else {
                            fs::remove_file(&file_path).map_err(|e| {
                                format!("failed to remove {}: {e}", file_path.display())
                            })?;
                        }
                        report.data_files_removed += 1;
                    }
                }
            }
        }
    }

    Ok(())
}

fn sync_rust_modules(
    out_dir: &Path,
    datasets: &[DatasetMeta],
    check_only: bool,
    report: &mut SyncReport,
) -> Result<(), String> {
    if !check_only {
        fs::create_dir_all(out_dir)
            .map_err(|e| format!("failed to create {}: {e}", out_dir.display()))?;
    }

    let mut expected_files: BTreeSet<String> = BTreeSet::new();

    for meta in datasets {
        let filename = format!("{}.rs", rust_name(&meta.module));
        expected_files.insert(filename.clone());

        let generated = module_source(meta);
        let formatted = format_with_rustfmt(&generated)?;

        let dst_path = out_dir.join(&filename);
        let existing = fs::read_to_string(&dst_path).ok();
        if existing.as_deref() != Some(formatted.as_str()) {
            if check_only {
                report
                    .drift
                    .push(format!("src/datasets/{filename} differs or is missing"));
            } else {
                fs::write(&dst_path, formatted)
                    .map_err(|e| format!("failed to write {}: {e}", dst_path.display()))?;
                report.rust_files_updated += 1;
            }
        }
    }

    let mod_filename = "mod.rs".to_owned();
    expected_files.insert(mod_filename.clone());
    let mod_generated = registry_source(datasets);
    let mod_formatted = format_with_rustfmt(&mod_generated)?;
    let mod_path = out_dir.join(&mod_filename);
    let mod_existing = fs::read_to_string(&mod_path).ok();
    if mod_existing.as_deref() != Some(mod_formatted.as_str()) {
        if check_only {
            report
                .drift
                .push("src/datasets/mod.rs differs or is missing".into());
        } else {
            fs::write(&mod_path, mod_formatted)
                .map_err(|e| format!("failed to write {}: {e}", mod_path.display()))?;
            report.rust_files_updated += 1;
        }
    }

    // Remove any stale `.rs` files in `src/datasets/`.
    if out_dir.is_dir() {
        for entry in fs::read_dir(out_dir)
            .map_err(|e| format!("failed to read {}: {e}", out_dir.display()))?
        {
            let entry = entry.map_err(|e| format!("failed to read entry: {e}"))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !expected_files.contains(&name) {
                if check_only {
                    report
                        .drift
                        .push(format!("stale file in src/datasets/{name}"));
                } else {
                    let path = entry.path();
                    if path.is_dir() {
                        fs::remove_dir_all(&path)
                            .map_err(|e| format!("failed to remove {}: {e}", path.display()))?;
                    } else {
                        fs::remove_file(&path)
                            .map_err(|e| format!("failed to remove {}: {e}", path.display()))?;
                    }
                    report.rust_files_removed += 1;
                }
            }
        }
    }

    Ok(())
}

fn format_with_rustfmt(source: &str) -> Result<String, String> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to launch `rustfmt`: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(source.as_bytes())
            .map_err(|e| format!("failed to write to `rustfmt` stdin: {e}"))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("failed to wait on `rustfmt`: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "`rustfmt` failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout).map_err(|e| format!("non-UTF-8 output from `rustfmt`: {e}"))
}

/// A Rust raw string literal with enough `#` delimiters to hold `value`.
fn raw_str(value: &str) -> String {
    let trimmed = value.trim_matches('\n');
    let mut hashes = String::from("#");
    while trimmed.contains(&format!("\"{hashes}")) {
        hashes.push('#');
    }
    format!("r{hashes}\"{trimmed}\"{hashes}")
}

/// Wrap bare `http://` / `https://` URLs in `<>` so rustdoc does not warn.
fn link_urls(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        let is_url = rest.starts_with("https://") || rest.starts_with("http://");
        if is_url {
            let prev = text[..i].chars().next_back();
            let boundary_ok = match prev {
                None => true,
                Some('<') | Some('(') => false,
                Some(c) if c.is_ascii_alphanumeric() || c == '_' => false,
                Some(_) => true,
            };
            if boundary_ok {
                let end_offset = rest
                    .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | ')'))
                    .unwrap_or(rest.len());
                out.push('<');
                out.push_str(&rest[..end_offset]);
                out.push('>');
                i += end_offset;
                continue;
            }
        }
        let ch = rest.chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// Greedy word wrap matching `generate_datasets.py`, so doc comments stay tidy.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut current_chars = 0usize;
    for word in text.split_whitespace() {
        let word_chars = word.chars().count();
        if current_chars > 0 && current_chars + 1 + word_chars > width {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
            current_chars = word_chars;
        } else {
            if current_chars > 0 {
                current.push(' ');
                current_chars += 1;
            }
            current.push_str(word);
            current_chars += word_chars;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn doc_block(meta: &DatasetMeta) -> String {
    let mut lines = vec![format!("//! {}", meta.title), "//!".to_owned()];
    for line in wrap(&meta.descr_long, 76) {
        let formatted = format!("//! {}", link_urls(&line));
        lines.push(formatted.trim_end().to_owned());
    }

    let source = meta.source.trim();
    if !source.is_empty() {
        lines.push("//!".to_owned());
        lines.push("//! # Source".to_owned());
        lines.push("//!".to_owned());
        let mut wrote_any = false;
        for paragraph in source.split('\n') {
            if !paragraph.trim().is_empty() {
                for line in wrap(paragraph, 76) {
                    let formatted = format!("//! {}", link_urls(&line));
                    lines.push(formatted.trim_end().to_owned());
                }
                lines.push("//!".to_owned());
                wrote_any = true;
            }
        }
        if wrote_any {
            lines.pop();
        }
    }

    let note = meta.note.trim();
    if !note.is_empty() {
        // Fenced as `text` so rustdoc does not try to compile the indented
        // variable list as a doctest.
        lines.push("//!".to_owned());
        lines.push("//! # Variables".to_owned());
        lines.push("//!".to_owned());
        lines.push("//! ```text".to_owned());
        for line in note.split('\n') {
            let formatted = format!("//! {line}");
            lines.push(formatted.trim_end().to_owned());
        }
        lines.push("//! ```".to_owned());
    }

    lines.join("\n")
}

/// Generate `src/datasets/<rust_name>.rs` for a single dataset.
pub fn module_source(meta: &DatasetMeta) -> String {
    let module = &meta.module;
    let (reader_mod, reader_fn) = match meta.kind {
        DataKind::Csv => ("csv", "read_csv"),
        DataKind::Dta => ("stata", "read_dta"),
    };
    let path = format!("../../data/{module}/{}", meta.file);
    let read = format!("crate::io::{reader_mod}::{reader_fn}(DATA)");
    let body = match transform_for(module) {
        Some(transform) => format!("crate::transforms::{transform}({read}?)"),
        None => read,
    };

    format!(
        r#"{doc}

use polars::prelude::DataFrame;

use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;
use crate::Dataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("{path}");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "{module}";
/// One-line title.
pub const TITLE: &str = {title};
/// Whose data this is.
pub const COPYRIGHT: &str = {copyright};
/// Papers and packages the data came from.
pub const SOURCE: &str = {source};
/// A one-sentence description.
pub const DESCRSHORT: &str = {descr_short};
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = {descr_long};
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = {note};

/// This data set as a registry entry, as found in [`crate::DATASETS`].
pub static DATASET: Dataset = Dataset {{
    name: NAME,
    title: TITLE,
    copyright: COPYRIGHT,
    source: SOURCE,
    descr_short: DESCRSHORT,
    descr_long: DESCRLONG,
    note: NOTE,
    loader: load,
}};

/// Load `{module}` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {{
    {body}
}}

/// Load `{module}` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {{
    NdarrayDataset::from_frame(&load()?)
}}
"#,
        doc = doc_block(meta),
        title = raw_str(&meta.title),
        copyright = raw_str(&meta.copyright),
        source = raw_str(&meta.source),
        descr_short = raw_str(&meta.descr_short),
        descr_long = raw_str(&meta.descr_long),
        note = raw_str(&meta.note),
    )
}

/// Generate `src/datasets/mod.rs`.
pub fn registry_source(datasets: &[DatasetMeta]) -> String {
    let mut ordered: Vec<&DatasetMeta> = datasets.iter().collect();
    ordered.sort_by_key(|meta| rust_name(&meta.module));

    let listing = ordered
        .iter()
        .map(|meta| {
            let rname = rust_name(&meta.module);
            let descr = meta.descr_short.trim().trim_end_matches('.');
            format!("//! | [`{rname}`] | {descr} |")
        })
        .collect::<Vec<_>>()
        .join("\n");

    let declarations = ordered
        .iter()
        .map(|meta| format!("pub mod {};", rust_name(&meta.module)))
        .collect::<Vec<_>>()
        .join("\n");

    let entries = ordered
        .iter()
        .map(|meta| format!("    &{}::DATASET,", rust_name(&meta.module)))
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"//! One module per data set, each with its documentation and a `load`.
//!
//! | Data set | Description |
//! |---|---|
{listing}

{declarations}

use crate::Dataset;

/// Every data set in the collection, ordered by name.
pub static DATASETS: &[&Dataset] = &[
{entries}
];
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_bare_urls_without_double_wrapping() {
        assert_eq!(
            link_urls("See https://CRAN.R-project.org/package=carData for details."),
            "See <https://CRAN.R-project.org/package=carData> for details."
        );
        assert_eq!(
            link_urls("Already <https://example.com> and [link](https://example.org)"),
            "Already <https://example.com> and [link](https://example.org)"
        );
    }

    #[test]
    fn picks_raw_string_hashes_safely() {
        assert_eq!(raw_str("hello"), r###"r#"hello"#"###);
        assert_eq!(raw_str("a\"#b"), "r##\"a\"#b\"##");
    }
}
