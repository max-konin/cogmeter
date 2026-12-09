//! The markdown of the diff report. Its shape is the template `diff.md.jinja`;
//! this module only prepares the cells.

use minijinja::{syntax::SyntaxConfig, value::Serde, Environment};
use serde_json::{json, Value};

use super::{
    diff::{Diff, Totals},
    file::FileScore,
    format::{badge, cell, num, plural, signed, verdict_bounds},
};

/// The long tail of trivial changes is collapsed; `scored` is sorted by priority.
const FILES_TABLE_LIMIT: usize = 15;

/// The whole report; `signals` is the JSON of the hidden block.
pub(crate) fn render(
    ctx: &Diff<'_>,
    totals: &Totals<'_>,
    scored: &[FileScore],
    skipped: &[(String, String)],
    errors: &[(String, String)],
    signals: &str,
) -> Result<String, String> {
    let mut env = Environment::new();
    // A line that holds only a tag leaves no empty line behind.
    let syntax = SyntaxConfig::builder()
        .trim_blocks(true)
        .build()
        .map_err(template_error)?;

    env.set_syntax(syntax);
    env.add_filter("plural", plural);

    let rows: Vec<Value> = scored.iter().map(|f| file_row(ctx, f)).collect();
    let (head, tail) = rows.split_at(rows.len().min(FILES_TABLE_LIMIT));
    let broken: Vec<&str> = scored
        .iter()
        .filter(|f| f.parse_errors)
        .map(|f| f.path.as_str())
        .collect();

    env.render_str(
        include_str!("diff.md.jinja"),
        Serde(json!({
            "range": ctx.range,
            "diff": num(totals.diff),
            "diff_verdict": badge(totals.diff_verdict),
            "impact": signed(totals.impact),
            "impact_verdict": badge(totals.impact_verdict),
            "scored": scored.len(),
            "head": head,
            "tail": tail,
            "skipped": skipped,
            "broken": broken,
            "errors": errors,
            "thresholds": verdict_bounds(&ctx.config.verdict),
            "signals": signals,
        })),
    )
    .map_err(template_error)
}

#[expect(clippy::needless_pass_by_value, reason = "the shape `map_err` wants")]
fn template_error(error: minijinja::Error) -> String {
    format!("diff report template: {error}")
}

/// The heaviest function only when it grew sharply, or when a new file starts heavy.
fn peak_cell(f: &FileScore) -> String {
    let Some(new) = f.new_readability.map(|r| r.peak) else {
        return "—".to_owned();
    };

    match f.old_readability.map(|r| r.peak) {
        Some(old) if new >= 2.0 * old && new - old >= 8.0 => {
            format!("⚠️ {}→{}", num(old), num(new))
        }
        None if new >= 15.0 => num(new),
        _ => "—".to_owned(),
    }
}

fn file_row(ctx: &Diff<'_>, f: &FileScore) -> Value {
    let churn = if f.added > 0 || f.deleted > 0 {
        format!("+{}/-{}", f.added, f.deleted)
    } else {
        "—".to_owned()
    };
    let risk = if f.risk_tags.is_empty() {
        "—".to_owned()
    } else {
        f.tags().join(", ")
    };
    let functions: Vec<Value> = f
        .touched
        .iter()
        .take(3)
        .map(|t| {
            json!({
                "name": cell(&t.name),
                "link": ctx.blob_link(&f.path, t.link_line()),
                "delta": signed(t.delta),
            })
        })
        .collect();

    json!({
        "name": cell(&short_name(&f.path)),
        "link": ctx.blob_link(&f.path, f.anchor_line),
        "status": f.status,
        "diff": num(f.diff_nested),
        "impact": signed(f.impact),
        "churn": churn,
        "peak": peak_cell(f),
        "risk": risk,
        "functions": functions,
    })
}

fn short_name(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    parts[parts.len().saturating_sub(2)..].join("/")
}
