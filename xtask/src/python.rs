//! Pure-Rust parser for upstream `Python/causaldata/<dataset>/data.py` files.
//!
//! Reads the Python source text directly so syncing needs no Python runtime.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Backing file format shipped by the upstream Python package.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataKind {
    Csv,
    Dta,
}

/// Parsed metadata for a single upstream dataset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetMeta {
    /// Original directory / dataset name (e.g. `"Mroz"`, `"thornton_hiv"`).
    pub module: String,
    /// Data file name inside `<python_pkg_dir>/<module>/` (e.g. `"Mroz.csv"`).
    pub file: String,
    pub kind: DataKind,
    pub title: String,
    pub copyright: String,
    pub source: String,
    pub descr_short: String,
    pub descr_long: String,
    pub note: String,
}

/// Read metadata for every dataset under `python_pkg_dir`.
pub fn read_all_metadata(python_pkg_dir: &Path) -> Result<Vec<DatasetMeta>, String> {
    let mut dir_names = Vec::new();
    for entry in fs::read_dir(python_pkg_dir)
        .map_err(|e| format!("failed to read {}: {e}", python_pkg_dir.display()))?
    {
        let entry = entry.map_err(|e| format!("failed to read dir entry: {e}"))?;
        let path = entry.path();
        if path.is_dir() && path.join("data.py").is_file() {
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| format!("non-UTF-8 directory name in {}", python_pkg_dir.display()))?;
            dir_names.push(name);
        }
    }
    dir_names.sort();

    if dir_names.is_empty() {
        return Err(format!(
            "no datasets (subdirectories with `data.py`) found in {}",
            python_pkg_dir.display()
        ));
    }

    let mut datasets = Vec::with_capacity(dir_names.len());
    for name in dir_names {
        let dir = python_pkg_dir.join(&name);
        let source_path = dir.join("data.py");
        let source = fs::read_to_string(&source_path)
            .map_err(|e| format!("failed to read {}: {e}", source_path.display()))?;
        let meta =
            parse_data_py(&name, &source).map_err(|e| format!("{}: {e}", source_path.display()))?;
        let data_file = dir.join(&meta.file);
        if !data_file.is_file() {
            return Err(format!(
                "dataset `{name}` references `{}` which does not exist at {}",
                meta.file,
                data_file.display()
            ));
        }
        datasets.push(meta);
    }

    Ok(datasets)
}

/// Parse a single `data.py` file's docstring, metadata constants, and data file.
pub fn parse_data_py(module: &str, source: &str) -> Result<DatasetMeta, String> {
    let bytes = source.as_bytes();
    let mut pos = 0;

    // 1. Optional module docstring (first non-whitespace/non-comment expression).
    skip_ws_and_comments(bytes, &mut pos);
    let docstring = if looks_like_string_start(bytes, pos) {
        parse_python_string(source, &mut pos)?
    } else {
        String::new()
    };

    // 2. Scan top-level lines (column 0) for `FIELD = <string literal>` or `__doc__`.
    let mut fields: BTreeMap<String, String> = BTreeMap::new();
    while pos < bytes.len() {
        // Move to start of a top-level statement; skip indented lines & comments.
        if bytes[pos] == b'\n' || bytes[pos] == b'\r' {
            pos += 1;
            continue;
        }
        if bytes[pos] == b'#' {
            skip_to_eol(bytes, &mut pos);
            continue;
        }
        if bytes[pos] == b' ' || bytes[pos] == b'\t' {
            skip_to_eol(bytes, &mut pos);
            continue;
        }

        // Parse leading identifier at column 0.
        let ident_start = pos;
        while pos < bytes.len() && is_ident_char(bytes[pos]) {
            pos += 1;
        }
        let ident = &source[ident_start..pos];

        if is_metadata_field(ident) {
            skip_horiz_ws(bytes, &mut pos);
            if pos < bytes.len() && bytes[pos] == b'=' {
                pos += 1;
                skip_horiz_ws(bytes, &mut pos);
                if source[pos..].starts_with("__doc__") {
                    pos += "__doc__".len();
                    fields.insert(ident.to_owned(), docstring.clone());
                } else if looks_like_string_start(bytes, pos) {
                    let value = parse_python_string(source, &mut pos)?;
                    fields.insert(ident.to_owned(), value);
                }
            }
        }
        skip_to_eol(bytes, &mut pos);
    }

    let (file, kind) = extract_data_file(source)?;
    let title = if !docstring.is_empty() {
        docstring
    } else {
        fields.remove("TITLE").unwrap_or_default()
    };

    Ok(DatasetMeta {
        module: module.to_owned(),
        file,
        kind,
        title,
        copyright: fields.remove("COPYRIGHT").unwrap_or_default(),
        source: fields.remove("SOURCE").unwrap_or_default(),
        descr_short: fields.remove("DESCRSHORT").unwrap_or_default(),
        descr_long: fields.remove("DESCRLONG").unwrap_or_default(),
        note: fields.remove("NOTE").unwrap_or_default(),
    })
}

fn is_metadata_field(ident: &str) -> bool {
    matches!(
        ident,
        "COPYRIGHT" | "TITLE" | "SOURCE" | "DESCRSHORT" | "DESCRLONG" | "NOTE"
    )
}

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn skip_horiz_ws(bytes: &[u8], pos: &mut usize) {
    while *pos < bytes.len() && matches!(bytes[*pos], b' ' | b'\t') {
        *pos += 1;
    }
}

fn skip_to_eol(bytes: &[u8], pos: &mut usize) {
    while *pos < bytes.len() && bytes[*pos] != b'\n' {
        *pos += 1;
    }
    if *pos < bytes.len() {
        *pos += 1;
    }
}

fn skip_ws_and_comments(bytes: &[u8], pos: &mut usize) {
    loop {
        while *pos < bytes.len() && bytes[*pos].is_ascii_whitespace() {
            *pos += 1;
        }
        if *pos < bytes.len() && bytes[*pos] == b'#' {
            skip_to_eol(bytes, pos);
        } else {
            break;
        }
    }
}

fn looks_like_string_start(bytes: &[u8], pos: usize) -> bool {
    if pos >= bytes.len() {
        return false;
    }
    match bytes[pos] {
        b'"' | b'\'' => true,
        b'r' | b'R' | b'u' | b'U' => {
            pos + 1 < bytes.len() && matches!(bytes[pos + 1], b'"' | b'\'')
        }
        _ => false,
    }
}

/// Parse a Python string literal (single/double or triple quoted, optionally `r`-prefixed).
fn parse_python_string(source: &str, pos: &mut usize) -> Result<String, String> {
    let bytes = source.as_bytes();
    let mut raw = false;
    if *pos < bytes.len() && matches!(bytes[*pos], b'r' | b'R' | b'u' | b'U') {
        raw = matches!(bytes[*pos], b'r' | b'R');
        *pos += 1;
    }

    if *pos >= bytes.len() || !matches!(bytes[*pos], b'"' | b'\'') {
        return Err("expected Python string literal".into());
    }
    let quote = bytes[*pos];
    let triple = *pos + 2 < bytes.len() && bytes[*pos + 1] == quote && bytes[*pos + 2] == quote;
    *pos += if triple { 3 } else { 1 };

    let mut out = String::new();
    while *pos < bytes.len() {
        let ch = source[*pos..]
            .chars()
            .next()
            .ok_or("unexpected EOF in string literal")?;

        if triple {
            if bytes[*pos] == quote
                && *pos + 2 < bytes.len()
                && bytes[*pos + 1] == quote
                && bytes[*pos + 2] == quote
            {
                *pos += 3;
                return Ok(out);
            }
        } else if bytes[*pos] == quote {
            *pos += 1;
            return Ok(out);
        } else if bytes[*pos] == b'\n' {
            return Err("unterminated single-line Python string literal".into());
        }

        if ch == '\\' {
            if raw {
                out.push('\\');
                *pos += 1;
                if *pos < bytes.len() {
                    let escaped = source[*pos..].chars().next().unwrap();
                    out.push(escaped);
                    *pos += escaped.len_utf8();
                }
                continue;
            }
            *pos += 1;
            if *pos >= bytes.len() {
                return Err("unterminated escape sequence in Python string literal".into());
            }
            let esc = source[*pos..].chars().next().unwrap();
            *pos += esc.len_utf8();
            match esc {
                '\n' => {} // line continuation
                '\r' => {
                    if *pos < bytes.len() && bytes[*pos] == b'\n' {
                        *pos += 1;
                    }
                }
                '\\' => out.push('\\'),
                '\'' => out.push('\''),
                '"' => out.push('"'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => {
                    out.push('\\');
                    out.push(other);
                }
            }
            continue;
        }

        out.push(ch);
        *pos += ch.len_utf8();
    }

    Err("unterminated Python string literal".into())
}

/// Extract `(filename, DataKind)` from `load_csv(__file__, ...)` or `join(filepath, ...)`.
fn extract_data_file(source: &str) -> Result<(String, DataKind), String> {
    if let Some(name) = find_second_string_arg(source, "load_csv(__file__,") {
        return Ok((name, DataKind::Csv));
    }
    if let Some(name) = find_second_string_arg(source, "join(filepath,") {
        let kind = if name.ends_with(".csv") {
            DataKind::Csv
        } else {
            DataKind::Dta
        };
        return Ok((name, kind));
    }
    Err("could not find `load_csv(__file__, ...)` or `join(filepath, ...)`".into())
}

fn find_second_string_arg(source: &str, prefix: &str) -> Option<String> {
    let idx = source.find(prefix)?;
    let rest = &source[idx + prefix.len()..];
    let bytes = rest.as_bytes();
    let mut pos = 0;
    while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
        pos += 1;
    }
    if !looks_like_string_start(bytes, pos) {
        return None;
    }
    parse_python_string(rest, &mut pos).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_csv_data_py() {
        let src = r#""""U.S. Women's Labor-Force Participation"""

from statsmodels.datasets import utils as du

COPYRIGHT = """Mroz, T. A. (1987)"""
TITLE = __doc__
SOURCE = """
Mroz, T. A. (1987) Econometrica.
"""
DESCRSHORT = """Data from Mroz (1987)"""
DESCRLONG = """Married women from PSID."""
NOTE = """::
    Number of observations - 753
"""

def _get_data():
    data = du.load_csv(__file__, 'Mroz.csv', sep=',')
    return data
"#;
        let meta = parse_data_py("Mroz", src).unwrap();
        assert_eq!(meta.module, "Mroz");
        assert_eq!(meta.file, "Mroz.csv");
        assert_eq!(meta.kind, DataKind::Csv);
        assert_eq!(meta.title, "U.S. Women's Labor-Force Participation");
        assert_eq!(meta.copyright, "Mroz, T. A. (1987)");
        assert_eq!(meta.descr_short, "Data from Mroz (1987)");
        assert_eq!(meta.descr_long, "Married women from PSID.");
        assert!(meta.note.contains("Number of observations - 753"));
    }

    #[test]
    fn parses_dta_data_py() {
        let src = r#""""Data from HIV experiment"""

COPYRIGHT = """Thornton (2008)"""
TITLE = __doc__
SOURCE = """Thornton 2008"""
DESCRSHORT = """HIV experiment."""
DESCRLONG = """Malawi experiment."""
NOTE = """::
    age - Age
"""

def _get_data():
    filename = join(filepath,'thornton_hiv.dta')
    return read_stata(filename)
"#;
        let meta = parse_data_py("thornton_hiv", src).unwrap();
        assert_eq!(meta.file, "thornton_hiv.dta");
        assert_eq!(meta.kind, DataKind::Dta);
    }

    #[test]
    fn parses_single_quoted_and_escaped_strings() {
        let src = r#""""Title with 'quotes'"""
COPYRIGHT = 'Author \'24'
TITLE = __doc__
SOURCE = "Line 1\nLine 2"
DESCRSHORT = "Short"
DESCRLONG = "Long"
NOTE = "Note"

def _get_data():
    return join(filepath, "sample.dta")
"#;
        let meta = parse_data_py("sample", src).unwrap();
        assert_eq!(meta.copyright, "Author '24");
        assert_eq!(meta.source, "Line 1\nLine 2");
        assert_eq!(meta.file, "sample.dta");
        assert_eq!(meta.kind, DataKind::Dta);
    }
}
