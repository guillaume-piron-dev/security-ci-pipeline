//! Reads a JSON configuration file and prints a one-line summary.
//! The code is deliberately small: the point of this repository is the CI pipeline.

use serde::Deserialize;
use std::{env, fs, process::ExitCode};

#[derive(Debug, Deserialize)]
struct Config {
    name: String,
    #[serde(default)]
    checks: Vec<String>,
}

fn summarize(text: &str) -> Result<String, serde_json::Error> {
    let config: Config = serde_json::from_str(text)?;
    Ok(format!("{}: {} check(s)", config.name, config.checks.len()))
}

fn main() -> ExitCode {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: security-ci-pipeline <config.json>");
        return ExitCode::from(2);
    };
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("cannot read {path}: {err}");
            return ExitCode::FAILURE;
        }
    };
    match summarize(&text) {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("invalid configuration: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::summarize;

    #[test]
    fn counts_checks() {
        let line = summarize(r#"{"name":"demo","checks":["secrets","sast"]}"#).unwrap();
        assert_eq!(line, "demo: 2 check(s)");
    }

    #[test]
    fn rejects_invalid_json() {
        assert!(summarize("{").is_err());
    }
}
