//! The `cogmeter` binary. For now it only validates and prints a policy file:
//!
//!     cogmeter config [path]   (default: ./cogmeter.toml, else built-in defaults)

use std::{env, fs, path::Path, process::ExitCode};

use cogmeter::config::Config;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("config") => print_config(args.get(1).map(String::as_str)),
        _ => Err("usage: cogmeter config [path]".to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("cogmeter: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Print the effective policy. A path that was given must exist; the default
/// `cogmeter.toml` may be absent, and then the built-in defaults apply.
fn print_config(explicit: Option<&str>) -> Result<(), String> {
    let path = explicit.unwrap_or("cogmeter.toml");
    let config = if Path::new(path).exists() {
        let text = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
        Config::from_toml(&text).map_err(|error| format!("{path}: {error}"))?
    } else if explicit.is_some() {
        return Err(format!("{path}: file not found"));
    } else {
        Config::default()
    };
    let text = toml::to_string(&config).map_err(|error| format!("cannot print config: {error}"))?;
    print!("{text}");
    Ok(())
}
