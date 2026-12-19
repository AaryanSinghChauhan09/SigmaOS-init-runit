// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! sigmaos-init-runit — runit run-script generator and validator.

use std::env;
use std::fs;
use std::process::ExitCode;

const USAGE: &str = "usage: sigmaos-init-runit <command> [args]\n\
commands:\n\
  render-run <exec-path> [args...]   emit runit ./run script\n\
  validate <file>                    validate runit ./run script\n\
  service-dir <name>                 print standard service path";

fn render_run(exec_path: &str, args: &[String]) -> Result<String, String> {
    if !exec_path.starts_with('/') || exec_path.contains('\n') {
        return Err(format!("exec path must be absolute: '{exec_path}'"));
    }
    let tail = if args.is_empty() {
        String::new()
    } else {
        format!(" {}", args.join(" "))
    };
    Ok(format!(
        "#!/bin/sh\nset -eu\nexec 2>&1\nexec {exec_path}{tail}\n"
    ))
}

fn validate_run(text: &str) -> Result<(), String> {
    let first = text.lines().next().unwrap_or_default().trim();
    if !first.starts_with("#!/bin/sh") && !first.starts_with("#!/usr/bin/env sh") {
        return Err("missing POSIX sh shebang".to_string());
    }
    if !text.lines().any(|l| l.trim_start().starts_with("exec /")) {
        return Err("missing 'exec /...' foreground entrypoint".to_string());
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
        "service-dir" => {
            let Some(name) = args.get(1) else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            if name.trim().is_empty() || name.contains(['/', ' ']) {
                eprintln!("sigmaos-init-runit: invalid service name '{name}'");
                return ExitCode::FAILURE;
            }
            println!("/etc/sv/{name}");
            ExitCode::SUCCESS
        }
        "render-run" => {
            let Some(exec_path) = args.get(1) else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            match render_run(exec_path, &args[2..]) {
                Ok(s) => {
                    print!("{s}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-init-runit: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "validate" => {
            let Some(file) = args.get(1) else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            let text = match fs::read_to_string(file) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("sigmaos-init-runit: {file}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match validate_run(&text) {
                Ok(()) => {
                    println!("valid: {file}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-init-runit: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        other => {
            eprintln!("sigmaos-init-runit: unknown command '{other}'");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
