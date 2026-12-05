//! Reading/writing `upstream.toml` and fetching the pinned upstream tree.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

/// Pinned upstream repository coordinates stored in `upstream.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpstreamConfig {
    pub repo: String,
    pub branch: String,
    pub rev: String,
    pub python_subdir: String,
}

impl UpstreamConfig {
    /// Load `upstream.toml` from `path`.
    pub fn load(path: &Path) -> Result<Self, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::parse(&content)
    }

    /// Parse the flat `key = "value"` format used by `upstream.toml`.
    pub fn parse(content: &str) -> Result<Self, String> {
        let mut repo = None;
        let mut branch = None;
        let mut rev = None;
        let mut python_subdir = None;

        for (line_no, raw_line) in content.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(format!(
                    "upstream.toml:{}: expected `key = \"value\"`",
                    line_no + 1
                ));
            };
            let key = key.trim();
            let value = parse_toml_string(value.trim()).ok_or_else(|| {
                format!(
                    "upstream.toml:{}: expected double-quoted string for `{key}`",
                    line_no + 1
                )
            })?;
            match key {
                "repo" => repo = Some(value),
                "branch" => branch = Some(value),
                "rev" => rev = Some(value),
                "python_subdir" => python_subdir = Some(value),
                other => {
                    return Err(format!(
                        "upstream.toml:{}: unknown key `{other}`",
                        line_no + 1
                    ));
                }
            }
        }

        Ok(Self {
            repo: repo.ok_or("upstream.toml missing `repo`")?,
            branch: branch.ok_or("upstream.toml missing `branch`")?,
            rev: rev.ok_or("upstream.toml missing `rev`")?,
            python_subdir: python_subdir.ok_or("upstream.toml missing `python_subdir`")?,
        })
    }

    /// Render `upstream.toml` deterministically.
    pub fn render(&self) -> String {
        format!(
            "# Pinned upstream revision of NickCH-K/causaldata.\n\
             # Managed by `cargo xtask sync` — do not edit manually unless pinning a specific commit.\n\
             repo = \"{}\"\n\
             branch = \"{}\"\n\
             rev = \"{}\"\n\
             python_subdir = \"{}\"\n",
            escape_toml(&self.repo),
            escape_toml(&self.branch),
            escape_toml(&self.rev),
            escape_toml(&self.python_subdir),
        )
    }

    /// Persist `upstream.toml` to `path`.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        fs::write(path, self.render())
            .map_err(|e| format!("failed to write {}: {e}", path.display()))
    }
}

fn parse_toml_string(raw: &str) -> Option<String> {
    let inner = raw.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next()? {
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                _ => return None,
            }
        } else {
            out.push(ch);
        }
    }
    Some(out)
}

fn escape_toml(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Query the upstream Git remote for the current commit SHA of `branch`.
pub fn resolve_remote_head(repo: &str, branch: &str) -> Result<String, String> {
    let ref_name = format!("refs/heads/{branch}");
    let output = Command::new("git")
        .args(["ls-remote", repo, &ref_name])
        .output()
        .map_err(|e| format!("failed to execute `git ls-remote`: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "`git ls-remote {repo} {ref_name}` failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let sha = stdout
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().next())
        .ok_or_else(|| format!("no remote ref `{ref_name}` found in `{repo}`"))?;

    if sha.len() < 7 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("unexpected commit SHA from git ls-remote: `{sha}`"));
    }

    Ok(sha.to_owned())
}

/// A directory holding the upstream `Python/causaldata` tree.
///
/// Cleans up its temporary checkout automatically when dropped if it was
/// fetched remotely.
pub struct UpstreamTree {
    pub python_pkg_dir: PathBuf,
    temp_dir: Option<PathBuf>,
}

impl Drop for UpstreamTree {
    fn drop(&mut self) {
        if let Some(dir) = self.temp_dir.take() {
            let _ = fs::remove_dir_all(dir);
        }
    }
}

/// Locate the `Python/causaldata` directory inside a local checkout.
pub fn open_local(local_path: &Path, python_subdir: &str) -> Result<UpstreamTree, String> {
    let candidate = local_path.join(python_subdir);
    let python_pkg_dir = if candidate.is_dir() {
        candidate
    } else if local_path.is_dir() && looks_like_python_pkg(local_path) {
        local_path.to_path_buf()
    } else {
        return Err(format!(
            "could not find `{python_subdir}` inside `{}`",
            local_path.display()
        ));
    };
    Ok(UpstreamTree {
        python_pkg_dir,
        temp_dir: None,
    })
}

fn looks_like_python_pkg(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries
        .flatten()
        .any(|entry| entry.path().join("data.py").is_file())
}

/// Fetch `rev` from `repo` into a temporary directory and return its Python
/// package directory.
///
/// For GitHub HTTPS URLs this downloads the archive tarball via `curl` + `tar`
/// (fast, no full git object history). For any other Git URL it falls back to
/// a shallow `git fetch --depth 1`.
pub fn fetch_remote(config: &UpstreamConfig, rev: &str) -> Result<UpstreamTree, String> {
    let temp_dir = create_temp_dir("causaldata-upstream")?;

    let root = if let Some(archive_url) = github_archive_url(&config.repo, rev) {
        fetch_tarball(&archive_url, &temp_dir)?
    } else {
        fetch_git_shallow(&config.repo, rev, &temp_dir)?
    };

    let python_pkg_dir = root.join(&config.python_subdir);
    if !python_pkg_dir.is_dir() {
        let _ = fs::remove_dir_all(&temp_dir);
        return Err(format!(
            "fetched upstream rev `{rev}`, but `{}` was not found inside it",
            config.python_subdir
        ));
    }

    Ok(UpstreamTree {
        python_pkg_dir,
        temp_dir: Some(temp_dir),
    })
}

fn github_archive_url(repo: &str, rev: &str) -> Option<String> {
    let trimmed = repo.trim_end_matches('/').trim_end_matches(".git");
    if trimmed.starts_with("https://github.com/") {
        Some(format!("{trimmed}/archive/{rev}.tar.gz"))
    } else {
        None
    }
}

fn fetch_tarball(url: &str, temp_dir: &Path) -> Result<PathBuf, String> {
    let archive_path = temp_dir.join("upstream.tar.gz");
    let extract_dir = temp_dir.join("extracted");
    fs::create_dir_all(&extract_dir)
        .map_err(|e| format!("failed to create {}: {e}", extract_dir.display()))?;

    let curl = Command::new("curl")
        .args(["-fsSL", url, "-o"])
        .arg(&archive_path)
        .output()
        .map_err(|e| format!("failed to run `curl`: {e}"))?;
    if !curl.status.success() {
        return Err(format!(
            "`curl -fsSL {url}` failed:\n{}",
            String::from_utf8_lossy(&curl.stderr)
        ));
    }

    let tar = Command::new("tar")
        .args(["-xzf"])
        .arg(&archive_path)
        .arg("-C")
        .arg(&extract_dir)
        .output()
        .map_err(|e| format!("failed to run `tar`: {e}"))?;
    if !tar.status.success() {
        return Err(format!(
            "`tar -xzf` failed:\n{}",
            String::from_utf8_lossy(&tar.stderr)
        ));
    }

    // GitHub tarballs unpack into a single `<repo>-<rev>/` top-level directory.
    let mut dirs = fs::read_dir(&extract_dir)
        .map_err(|e| format!("failed to read {}: {e}", extract_dir.display()))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_dir());

    match (dirs.next(), dirs.next()) {
        (Some(single), None) => Ok(single),
        _ => Ok(extract_dir),
    }
}

fn fetch_git_shallow(repo: &str, rev: &str, temp_dir: &Path) -> Result<PathBuf, String> {
    let checkout_dir = temp_dir.join("repo");
    fs::create_dir_all(&checkout_dir)
        .map_err(|e| format!("failed to create {}: {e}", checkout_dir.display()))?;

    run_git(&checkout_dir, &["init", "-q"])?;
    run_git(&checkout_dir, &["remote", "add", "origin", repo])?;
    run_git(&checkout_dir, &["fetch", "--depth", "1", "origin", rev])?;
    run_git(&checkout_dir, &["checkout", "-q", "FETCH_HEAD"])?;

    Ok(checkout_dir)
}

fn run_git(cwd: &Path, args: &[&str]) -> Result<(), String> {
    let output = Command::new("git")
        .current_dir(cwd)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("failed to run `git {}`: {e}", args.join(" ")))?;
    if !output.status.success() {
        return Err(format!(
            "`git {}` failed:\n{}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

fn create_temp_dir(prefix: &str) -> Result<PathBuf, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    let dir = std::env::temp_dir().join(format!("{prefix}-{pid}-{nanos}"));
    fs::create_dir_all(&dir).map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_upstream_toml() {
        let cfg = UpstreamConfig {
            repo: "https://github.com/NickCH-K/causaldata".into(),
            branch: "main".into(),
            rev: "94e0c05b394597b65fd7b3722b3fbd62f7a6c113".into(),
            python_subdir: "Python/causaldata".into(),
        };
        let rendered = cfg.render();
        let parsed = UpstreamConfig::parse(&rendered).unwrap();
        assert_eq!(parsed, cfg);
    }

    #[test]
    fn builds_github_archive_url() {
        assert_eq!(
            github_archive_url("https://github.com/NickCH-K/causaldata", "abc123").as_deref(),
            Some("https://github.com/NickCH-K/causaldata/archive/abc123.tar.gz")
        );
        assert_eq!(
            github_archive_url("https://github.com/NickCH-K/causaldata.git", "abc123").as_deref(),
            Some("https://github.com/NickCH-K/causaldata/archive/abc123.tar.gz")
        );
        assert_eq!(
            github_archive_url("git@github.com:NickCH-K/causaldata.git", "abc123"),
            None
        );
    }
}
