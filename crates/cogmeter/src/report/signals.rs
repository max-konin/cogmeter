//! The `<!--SIGNALS {json} -->` block. An interface for skills: adding fields is
//! fine, renaming or removing one breaks them.

use serde_json::{json, Value};

use super::{
    diff::Diff,
    file::{FileScore, TouchedFn, HEAVY_IMPACT},
    format::{json_num, num, signed},
};
use crate::score::Readability;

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

pub(crate) fn file_signal(ctx: &Diff<'_>, f: &FileScore) -> Value {
    let mut signal = json!({
        "path": f.path,
        "link": ctx.blob_link(&f.path, f.anchor_line),
        "status": f.status.to_string(),
        "diffNested": json_num(f.diff_nested),
        "impactDelta": json_num(f.impact),
        "added": f.added,
        "deleted": f.deleted,
        "riskTags": f.tags(),
        "noDirectSpec": f.no_direct_spec,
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

pub(crate) fn review_first(ctx: &Diff<'_>, scored: &[FileScore]) -> Value {
    scored
        .iter()
        .filter(|f| f.priority > 0.0)
        .take(5)
        .map(|f| {
            json!({
                "path": f.path,
                "link": ctx.blob_link(&f.path, f.anchor_line),
                "priority": json_num(f.priority),
                "why": reasons(f),
                "fns": f.touched.iter().take(3).map(|t| fn_signal(ctx, &f.path, t)).collect::<Vec<_>>(),
            })
        })
        .collect()
}

/// A file that removes this much impact is a refactor worth a look.
const BIG_REFACTOR: f64 = -40.0;
/// Changed lines that score this much are named as a reason on their own.
const HEAVY_DIFF: f64 = 80.0;

/// Why a file is among the first to review, in words.
fn reasons(f: &FileScore) -> Vec<String> {
    let mut why: Vec<String> = Vec::new();

    if !f.risk_tags.is_empty() {
        why.push(format!("{} path", f.tags().join("/")));
    }

    if f.no_direct_spec {
        why.push("no direct spec".to_owned());
    }

    if f.impact >= HEAVY_IMPACT {
        why.push(format!("impact {}", signed(f.impact)));
    } else if f.impact <= BIG_REFACTOR {
        why.push(format!("refactor {}", signed(f.impact)));
    } else if f.diff_nested >= HEAVY_DIFF {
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

pub(crate) fn risk_flags(ctx: &Diff<'_>, scored: &[FileScore]) -> Value {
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
        "noDirectSpec": scored.iter().filter(|f| f.no_direct_spec).map(|f| f.path.clone()).collect::<Vec<_>>(),
        "pathRisk": scored.iter().filter(|f| !f.risk_tags.is_empty()).map(|f| json!({ "path": f.path, "tags": f.tags() })).collect::<Vec<_>>(),
        "bigRefactor": scored.iter().filter(|f| f.impact <= BIG_REFACTOR).map(|f| json!({ "path": f.path, "delta": json_num(f.impact) })).collect::<Vec<_>>(),
        "hotspots": hotspots.iter().take(8).map(|(f, t)| json!({
            "path": f.path,
            "fn": t.name,
            "delta": json_num(t.delta),
            "headNested": json_num(t.head_nested),
            "link": ctx.blob_link(&f.path, t.link_line()),
        })).collect::<Vec<_>>(),
    })
}
