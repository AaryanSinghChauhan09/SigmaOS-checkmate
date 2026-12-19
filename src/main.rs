// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! sigmaos-checkmate — host readiness and policy checklist verifier.

use std::env;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: sigmaos-checkmate <command> [args]\n\
commands:\n\
  check-paths [path...]     verify required paths exist (exits 1 if any missing)\n\
  os-release [path]         validate /etc/os-release style KEY=VALUE file";

fn check_paths(paths: &[&str]) -> Vec<String> {
    paths
        .iter()
        .filter(|p| !Path::new(p).exists())
        .map(|p| (*p).to_string())
        .collect()
}

fn validate_os_release(text: &str) -> Result<(), String> {
    let mut has_id = false;
    let mut has_name = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == "ID" && !v.trim().is_empty() {
                has_id = true;
            }
            if (k.trim() == "NAME" || k.trim() == "PRETTY_NAME") && !v.trim().is_empty() {
                has_name = true;
            }
        }
    }
    if !has_id || !has_name {
        return Err("os-release must define non-empty ID and NAME/PRETTY_NAME".to_string());
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match cmd {
        "-h" | "--help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        "check-paths" => {
            let defaults = ["/etc/os-release", "/proc", "/usr/bin"];
            let refs: Vec<&str> = if args.len() > 1 {
                args[1..].iter().map(String::as_str).collect()
            } else {
                defaults.to_vec()
            };
            let missing = check_paths(&refs);
            if missing.is_empty() {
                println!("ok: {} path(s) present", refs.len());
                ExitCode::SUCCESS
            } else {
                for m in missing {
                    eprintln!("missing: {m}");
                }
                ExitCode::FAILURE
            }
        }
        "os-release" => {
            let path = args.get(1).map(String::as_str).unwrap_or("/etc/os-release");
            let text = match std::fs::read_to_string(path) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("sigmaos-checkmate: {path}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match validate_os_release(&text) {
                Ok(()) => {
                    println!("valid: {path}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-checkmate: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        other => {
            eprintln!("sigmaos-checkmate: unknown command '{other}'");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
