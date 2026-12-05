use serde_json::Value;
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let mut build = Command::new(env!("CARGO"));
    build
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "build",
            "--bins",
            "--message-format=json-render-diagnostics",
        ])
        .stderr(Stdio::inherit());
    if !cfg!(debug_assertions) {
        build.arg("--release");
    }

    let output = build.output()?;
    if !output.status.success() {
        return Ok(ExitCode::FAILURE);
    }

    let mut days = BTreeMap::new();
    for line in std::str::from_utf8(&output.stdout)?.lines() {
        let message: Value = serde_json::from_str(line)?;
        if message["reason"] != "compiler-artifact" || message["target"]["kind"][0] != "bin" {
            continue;
        }
        if let (Some(name), Some(executable)) = (
            message["target"]["name"].as_str(),
            message["executable"].as_str(),
        ) && name.strip_prefix("day").is_some_and(|number| {
            number.len() == 2 && number.bytes().all(|digit| digit.is_ascii_digit())
        }) {
            days.insert(name.to_owned(), executable.to_owned());
        }
    }

    if days.is_empty() {
        eprintln!("No day binaries found. Add one at src/bin/day01/main.rs.");
        return Ok(ExitCode::FAILURE);
    }

    let mut total = Duration::ZERO;
    let mut exit_code = ExitCode::SUCCESS;
    for (name, executable) in days {
        println!("\n{name}");
        io::stdout().flush()?;
        let start = Instant::now();
        let status = Command::new(executable).status();
        let elapsed = start.elapsed();
        total += elapsed;

        println!("Time: {elapsed:.3?}");
        match status {
            Ok(status) if status.success() => {}
            Ok(status) => {
                eprintln!("{name} failed ({status})");
                exit_code = ExitCode::FAILURE;
            }
            Err(error) => {
                eprintln!("Could not run {name}: {error}");
                exit_code = ExitCode::FAILURE;
            }
        }
    }
    println!("\nTotal: {total:.3?}");
    Ok(exit_code)
}
