use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct HeaderBlock {
    path: String,
    rules: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct XtaskConfig {
    public_dir: String,
    content_subdir: String,
    static_dirs: Vec<String>,
    static_files: Vec<String>,
    markdown_dirs: Vec<String>,
    root_markdown_files: Vec<String>,
    headers: Vec<HeaderBlock>,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("help");

    let res = match cmd {
        "prepare-assets" => cmd_prepare_assets(),
        "build-cf" => cmd_build_cf(),
        "check" => cmd_check(),
        "dev" => cmd_dev(),
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        other => {
            eprintln!("Unknown xtask command: {other}");
            print_help();
            Err(io::Error::other("unknown command"))
        }
    };

    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("xtask failed: {err}");
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "SIAR xtask runner (configured via xtask/config.ron)\n\n\
         Usage:\n  \
           cargo xtask prepare-assets   Copy static assets and original .md files into ./public\n  \
           cargo xtask build-cf         Prepare assets and run worker-build --release\n  \
           cargo xtask check            Run cargo test and wasm32-unknown-unknown check\n  \
           cargo xtask dev              Run local Axum server (cargo run --package siar-site)"
    );
}

fn load_config() -> io::Result<XtaskConfig> {
    let raw = fs::read_to_string("xtask/config.ron")?;
    ron::from_str(&raw).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
}

fn cmd_prepare_assets() -> io::Result<()> {
    let cfg = load_config()?;
    let public = Path::new(&cfg.public_dir);
    if public.exists() {
        fs::remove_dir_all(public)?;
    }
    fs::create_dir_all(public)?;

    for dir in &cfg.static_dirs {
        let src = Path::new(dir);
        if src.is_dir() {
            copy_dir_recursive(src, &public.join(dir))?;
        }
    }

    for file in &cfg.static_files {
        let src = Path::new(file);
        if src.is_file() {
            fs::copy(src, public.join(file))?;
        }
    }

    let content_root = public.join(&cfg.content_subdir);
    let mut md_count = 0usize;

    for md_dir in &cfg.markdown_dirs {
        let src = Path::new(md_dir);
        if src.is_dir() {
            md_count += copy_markdown_tree(src, src, &content_root.join(md_dir))?;
        }
    }

    for root_md in &cfg.root_markdown_files {
        let src = Path::new(root_md);
        if src.is_file() {
            fs::create_dir_all(&content_root)?;
            fs::copy(src, content_root.join(root_md))?;
            md_count += 1;
        }
    }

    let mut headers_out = String::new();
    for block in &cfg.headers {
        headers_out.push_str(&block.path);
        headers_out.push('\n');
        for rule in &block.rules {
            headers_out.push_str("  ");
            headers_out.push_str(rule);
            headers_out.push('\n');
        }
        headers_out.push('\n');
    }
    fs::write(public.join("_headers"), headers_out)?;

    println!(
        "Prepared Cloudflare assets in ./{} ({} original .md files preserved)",
        cfg.public_dir, md_count
    );
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target)?;
        } else {
            fs::copy(&path, &target)?;
        }
    }
    Ok(())
}

fn copy_markdown_tree(base: &Path, dir: &Path, dst_base: &Path) -> io::Result<usize> {
    let mut count = 0usize;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        if path.is_dir() {
            if name == "book" {
                continue;
            }
            count += copy_markdown_tree(base, &path, dst_base)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
            let rel = path.strip_prefix(base).map_err(io::Error::other)?;
            let target = dst_base.join(rel);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&path, &target)?;
            count += 1;
        }
    }
    Ok(count)
}

fn cmd_build_cf() -> io::Result<()> {
    cmd_prepare_assets()?;
    run_cmd("worker-build", &["--release"])
}

fn cmd_check() -> io::Result<()> {
    run_cmd("cargo", &["test", "--package", "siar-site"])?;
    run_cmd(
        "cargo",
        &["check", "--package", "siar-site", "--target", "wasm32-unknown-unknown"],
    )
}

fn cmd_dev() -> io::Result<()> {
    run_cmd("cargo", &["run", "--package", "siar-site"])
}

fn run_cmd(program: &str, args: &[&str]) -> io::Result<()> {
    let cargo_bin = PathBuf::from(env::var("CARGO").unwrap_or_else(|_| program.to_string()));
    let bin = if program == "cargo" {
        cargo_bin.as_os_str()
    } else {
        std::ffi::OsStr::new(program)
    };
    let status = Command::new(bin).args(args).status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "Command `{program} {}` exited with {status}",
            args.join(" ")
        )));
    }
    Ok(())
}
