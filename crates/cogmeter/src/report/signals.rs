//! The `<!--SIGNALS {json} -->` block. An interface for skills: adding fields is
//! fine, renaming or removing one breaks them.

use serde_json::{json, Value};

use super::{
    diff::{Diff, Totals},
    file::{FileScore, TouchedFn},
    format::{json_num, num, signed},
};
use crate::{config::Thresholds, score::Readability};

fn readability_json(r: Option<Readability>) -> Value {
    r.map_or(Value::Null, |r| json!({ "peak": json_num(r.peak) }))
}

fn fn_signal(ctx: &Diff<'_>, path: &str, f: &TouchedFn) -> Value {
    json!({
        "name": f.name,
        "delta": json_num(f.delta),
        "headNested": json_num(f.head_nested),
        "link": ctx.blob_link(path, f.link_line()),
    })
}

/// The whole SIGNALS JSON. It is an interface: skills and agents parse it.
pub(crate) fn of(
    ctx: &Diff<'_>,
    totals: &Totals<'_>,
    scored: &[FileScore],
    skipped: usize,
) -> Value {
    let options = ctx.options;

    json!({
        "pr": options.pr,
        "repo": options.repo,
        "headSha": options.head_sha,
        "base": options.base,
        "head": options.head,
        "totals": {
            "diffNested": json_num(totals.diff),
            "impact": json_num(totals.impact),
            "diffVerdict": totals.diff_verdict.label,
            "impactVerdict": totals.impact_verdict.label,
            "filesScored": scored.len(),
            "filesSkipped": skipped,
        },
        "files": scored.iter().map(|f| file_signal(ctx, f)).collect::<Vec<_>>(),
        "reviewFirst": review_first(ctx, scored),
        "riskFlags": risk_flags(ctx, scored),
    })
}

fn file_signal(ctx: &Diff<'_>, f: &FileScore) -> Value {
    let mut signal = json!({
        "path": f.path,
        "link": ctx.blob_link(&f.path, f.anchor_line),
        "status": f.status.to_string(),
        "diffNested": json_num(f.diff_nested),
        "impactDelta": json_num(f.impact),
        "added": f.added,
        "deleted": f.deleted,
        "riskTags": f.tags(),
        "priority": json_num(f.priority),
        "readability": { "old": readability_json(f.old_readability), "new": readability_json(f.new_readability) },
        "topFns": f.touched.iter().take(3).map(|t| fn_signal(ctx, &f.path, t)).collect::<Vec<_>>(),
    });

    // Only on a file that did not parse cleanly, so other reports stay as they were.
    if f.parse_errors {
        signal["parseErrors"] = Value::Bool(true);
    }

    signal
}

fn review_first(ctx: &Diff<'_>, scored: &[FileScore]) -> Value {
    scored
        .iter()
        .filter(|f| f.priority > 0.0)
        .take(5)
        .map(|f| {
            json!({
                "path": f.path,
                "link": ctx.blob_link(&f.path, f.anchor_line),
                "priority": json_num(f.priority),
                "why": reasons(f, &ctx.config.thresholds),
                "fns": f.touched.iter().take(3).map(|t| fn_signal(ctx, &f.path, t)).collect::<Vec<_>>(),
            })
        })
        .collect()
}

/// Why a file is among the first to review, in words.
fn reasons(f: &FileScore, thresholds: &Thresholds) -> Vec<String> {
    let mut why: Vec<String> = Vec::new();

    if !f.risk_tags.is_empty() {
        why.push(format!("{} path", f.tags().join("/")));
    }

    if f.impact >= thresholds.heavy {
        why.push(format!("impact {}", signed(f.impact)));
    } else if f.impact <= thresholds.refactor {
        why.push(format!("refactor {}", signed(f.impact)));
    } else if f.diff_nested >= thresholds.heavy {
        why.push(format!("diff nested {}", num(f.diff_nested)));
    }

    if f.status == 'A' {
        why.push("new file".to_owned());
    }

    if why.is_empty() {
        why.push(format!(
            "diff nested {}, churn +{}/-{}",
            num(f.diff_nested),
            f.added,
            f.deleted
        ));
    }

    why
}

fn risk_flags(ctx: &Diff<'_>, scored: &[FileScore]) -> Value {
    let hotspot = ctx.config.thresholds.hotspot;
    let mut hotspots: Vec<(&FileScore, &TouchedFn)> = scored
        .iter()
        .flat_map(|f| f.touched.iter().map(move |t| (f, t)))
        .filter(|(_, t)| t.head_nested >= hotspot || t.delta >= hotspot)
        .collect();

    hotspots.sort_by(|(_, a), (_, b)| {
        b.head_nested
            .max(b.delta)
            .total_cmp(&a.head_nested.max(a.delta))
    });

    json!({
        "pathRisk": scored.iter().filter(|f| !f.risk_tags.is_empty()).map(|f| json!({ "path": f.path, "tags": f.tags() })).collect::<Vec<_>>(),
        "bigRefactor": scored.iter().filter(|f| f.impact <= ctx.config.thresholds.refactor).map(|f| json!({ "path": f.path, "delta": json_num(f.impact) })).collect::<Vec<_>>(),
        "hotspots": hotspots.iter().take(8).map(|(f, t)| json!({
            "path": f.path,
            "fn": t.name,
            "delta": json_num(t.delta),
            "headNested": json_num(t.head_nested),
            "link": ctx.blob_link(&f.path, t.link_line()),
        })).collect::<Vec<_>>(),
    })
}
