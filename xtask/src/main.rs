//! Maintainer task runner for `causaldata-rs`.
//!
//! Invoke via the `.cargo/config.toml` alias:
//!
//! ```sh
//! cargo xtask check-upstream
//! cargo xtask sync
//! cargo xtask sync --update
//! cargo xtask sync --local /path/to/causaldata
//! cargo xtask sync --check
//! cargo xtask verify
//! ```

mod codegen;
mod python;
mod upstream;

use std::env;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use upstream::UpstreamConfig;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let Some(cmd) = args.next() else {
        print_usage();
        return Err("missing subcommand".into());
    };

    let rest: Vec<String> = args.collect();
    match cmd.as_str() {
        "sync" => cmd_sync(&rest),
        "check-upstream" => cmd_check_upstream(&rest),
        "verify" => cmd_verify(&rest),
        "-h" | "--help" | "help" => {
            print_usage();
            Ok(())
        }
        other => {
            print_usage();
            Err(format!("unknown subcommand `{other}`"))
        }
    }
}

fn workspace_root() -> PathBuf {
    // CARGO_MANIFEST_DIR is `<workspace>/xtask` when invoked via `cargo xtask`.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives directly inside workspace root")
        .to_path_buf()
}

fn cmd_check_upstream(args: &[String]) -> Result<(), String> {
    let mut write_github_output = env::var_os("GITHUB_OUTPUT").is_some();
    for arg in args {
        match arg.as_str() {
            "--github-output" => write_github_output = true,
            "-h" | "--help" => {
                println!(
                    "Usage: cargo xtask check-upstream [--github-output]\n\n\
                     Compares the pinned rev in upstream.toml against the upstream remote branch HEAD."
                );
                return Ok(());
            }
            other => return Err(format!("unknown flag for `check-upstream`: `{other}`")),
        }
    }

    let root = workspace_root();
    let cfg = UpstreamConfig::load(&root.join("upstream.toml"))?;
    let latest = upstream::resolve_remote_head(&cfg.repo, &cfg.branch)?;
    let changed = latest != cfg.rev;

    println!("upstream repo:  {} ({})", cfg.repo, cfg.branch);
    println!("pinned rev:     {}", cfg.rev);
    println!("latest rev:     {latest}");
    println!(
        "status:         {}",
        if changed {
            "update available"
        } else {
            "up to date"
        }
    );

    if write_github_output && let Ok(output_path) = env::var("GITHUB_OUTPUT") {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&output_path)
            .map_err(|e| format!("failed to open GITHUB_OUTPUT `{output_path}`: {e}"))?;
        writeln!(file, "changed={changed}")
            .and_then(|_| writeln!(file, "current_rev={}", cfg.rev))
            .and_then(|_| writeln!(file, "latest_rev={latest}"))
            .and_then(|_| writeln!(file, "repo={}", cfg.repo))
            .map_err(|e| format!("failed to write GITHUB_OUTPUT: {e}"))?;
    }

    Ok(())
}

fn cmd_sync(args: &[String]) -> Result<(), String> {
    let mut local_path: Option<PathBuf> = None;
    let mut explicit_rev: Option<String> = None;
    let mut update = false;
    let mut check_only = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--local" => {
                i += 1;
                let value = args.get(i).ok_or("`--local` requires a path argument")?;
                local_path = Some(PathBuf::from(value));
            }
            "--rev" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or("`--rev` requires a commit/tag argument")?;
                explicit_rev = Some(value.clone());
            }
            "--update" => update = true,
            "--check" => check_only = true,
            "-h" | "--help" => {
                println!(
                    "Usage: cargo xtask sync [OPTIONS]\n\n\
                     Options:\n\
                     \x20 --local <PATH>   Sync from a local checkout of causaldata instead of fetching\n\
                     \x20 --rev <REV>      Sync to a specific upstream commit SHA or tag (updates upstream.toml)\n\
                     \x20 --update         Resolve latest upstream branch HEAD and update upstream.toml\n\
                     \x20 --check          Verify data/ and src/datasets/ match upstream without modifying files"
                );
                return Ok(());
            }
            other => return Err(format!("unknown flag for `sync`: `{other}`")),
        }
        i += 1;
    }

    if update && explicit_rev.is_some() {
        return Err("`--update` and `--rev` cannot be used together".into());
    }
    if update && local_path.is_some() {
        return Err("`--update` cannot be combined with `--local`".into());
    }

    let root = workspace_root();
    let config_path = root.join("upstream.toml");
    let mut cfg = UpstreamConfig::load(&config_path)?;

    let target_rev = if update {
        let latest = upstream::resolve_remote_head(&cfg.repo, &cfg.branch)?;
        println!("resolved upstream {} HEAD -> {latest}", cfg.branch);
        Some(latest)
    } else {
        explicit_rev
    };

    let tree = if let Some(ref local) = local_path {
        println!("reading upstream data from local path {}", local.display());
        upstream::open_local(local, &cfg.python_subdir)?
    } else {
        let rev = target_rev.as_deref().unwrap_or(&cfg.rev);
        println!("fetching {} @ {rev}...", cfg.repo);
        upstream::fetch_remote(&cfg, rev)?
    };

    let datasets = python::read_all_metadata(&tree.python_pkg_dir)?;
    let report = codegen::sync_crate(&root, &tree.python_pkg_dir, &datasets, check_only)?;

    if check_only {
        if !report.drift.is_empty() {
            eprintln!("drift detected ({} issue(s)):", report.drift.len());
            for item in &report.drift {
                eprintln!("  - {item}");
            }
            return Err("generated files or data/ are out of sync with upstream".into());
        }
        println!(
            "check passed: {} datasets in data/ and src/datasets/ match upstream",
            report.datasets_count
        );
        return Ok(());
    }

    if let Some(new_rev) = target_rev
        && cfg.rev != new_rev
    {
        cfg.rev = new_rev;
        cfg.save(&config_path)?;
        println!("updated upstream.toml -> rev = {}", cfg.rev);
    }

    println!(
        "synced {} datasets (data: +{} updated, -{} removed; rust: +{} updated, -{} removed)",
        report.datasets_count,
        report.data_files_updated,
        report.data_files_removed,
        report.rust_files_updated,
        report.rust_files_removed,
    );

    Ok(())
}

fn cmd_verify(args: &[String]) -> Result<(), String> {
    let mut offline = false;
    for arg in args {
        match arg.as_str() {
            "--offline" => offline = true,
            "-h" | "--help" => {
                println!(
                    "Usage: cargo xtask verify [--offline]\n\n\
                     Runs cargo fmt --check, clippy, tests (default + --no-default-features), and xtask tests."
                );
                return Ok(());
            }
            other => return Err(format!("unknown flag for `verify`: `{other}`")),
        }
    }

    let root = workspace_root();
    run_cargo(&root, &["fmt", "--all", "--", "--check"])?;

    let mut clippy = vec!["clippy", "--workspace", "--all-targets"];
    if offline {
        clippy.push("--offline");
    }
    clippy.extend(["--", "-D", "warnings"]);
    run_cargo(&root, &clippy)?;

    let mut test_default = vec!["test"];
    if offline {
        test_default.push("--offline");
    }
    run_cargo(&root, &test_default)?;

    let mut test_no_default = vec!["test", "--no-default-features"];
    if offline {
        test_no_default.push("--offline");
    }
    run_cargo(&root, &test_no_default)?;

    let mut test_xtask = vec!["test", "--package", "xtask"];
    if offline {
        test_xtask.push("--offline");
    }
    run_cargo(&root, &test_xtask)?;

    println!("all verification checks passed");
    Ok(())
}

fn run_cargo(root: &Path, args: &[&str]) -> Result<(), String> {
    println!("==> cargo {}", args.join(" "));
    let status = Command::new("cargo")
        .current_dir(root)
        .args(args)
        .status()
        .map_err(|e| format!("failed to run `cargo {}`: {e}", args.join(" ")))?;
    if !status.success() {
        return Err(format!("`cargo {}` failed", args.join(" ")));
    }
    Ok(())
}

fn print_usage() {
    println!(
        "cargo xtask <SUBCOMMAND>\n\n\
         Subcommands:\n\
         \x20 check-upstream   Check if NickCH-K/causaldata has newer commits than upstream.toml\n\
         \x20 sync             Sync data/ and regenerate src/datasets/ from upstream\n\
         \x20 verify           Run fmt, clippy, and test suite across features and xtask"
    );
}
