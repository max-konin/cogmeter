//! One diff under several policies, side by side.

use std::{fmt::Write as _, path::PathBuf};

use serde_json::Value;

use super::{
    diff::{diff, DiffOptions},
    format::{num, signed},
};
use crate::config::Config;

/// One diff scored under several policies, side by side; the defaults come first.
pub fn compare(options: &DiffOptions, policies: &[PathBuf]) -> Result<String, String> {
    let mut rows = vec![("(defaults)".to_owned(), Config::default())];

    for path in policies {
        let label = path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );

        rows.push((label, Config::load(&options.repo_root, Some(path))?));
    }

    // Policies are compared on the same files: those the repo's own policy scores.
    let own = Config::load(&options.repo_root, None)?;

    for (_, config) in &mut rows {
        config.exclude.clone_from(&own.exclude);
        config.tests.clone_from(&own.tests);
    }

    let mut table = "| policy | diff | impact Δ | hotspots |\n|---|---:|---:|---:|\n".to_owned();
    let mut details = String::new();

    for (label, config) in &rows {
        let signals = diff(options, config)?.signals;
        let totals = &signals["totals"];
        let number = |v: &Value| v.as_f64().unwrap_or(0.0);
        let hotspots = signals["riskFlags"]["hotspots"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let _ = writeln!(
            table,
            "| {label} | {} {} | {} {} | {} |",
            num(number(&totals["diffNested"])),
            totals["diffVerdict"].as_str().unwrap_or(""),
            signed(number(&totals["impact"])),
            totals["impactVerdict"].as_str().unwrap_or(""),
            hotspots.len()
        );
        let _ = writeln!(details, "\n{label} hotspots:");

        for h in &hotspots {
            let _ = writeln!(
                details,
                "  {:>6}  {}  {}",
                num(number(&h["headNested"])),
                h["path"].as_str().unwrap_or(""),
                h["fn"].as_str().unwrap_or("")
            );
        }

        if hotspots.is_empty() {
            details.push_str("  (none)\n");
        }
    }

    Ok(table + &details)
}
