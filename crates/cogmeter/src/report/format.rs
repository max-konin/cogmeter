//! How numbers and links appear in reports.

use std::fmt::Write as _;

use serde_json::{json, Value};

use crate::{config::Verdict, score::round2};

/// A number for people: no `.0` on whole numbers, no `-0`.
pub(crate) fn num(n: f64) -> String {
    format!("{}", n + 0.0)
}

/// A number for the signals JSON: whole numbers as integers (`4`, not `4.0`).
pub(crate) fn json_num(n: f64) -> Value {
    let text = num(n);

    // Whole numbers become integers (`4`, not `4.0`); a fraction keeps its exact
    // f64, which reparsing the text could round.
    if text.contains('.') {
        json!(n)
    } else {
        serde_json::from_str(&text).unwrap_or(Value::Null)
    }
}

/// Signed delta: `+12`, `-3`, `0`.
pub(crate) fn signed(n: f64) -> String {
    if n > 0.0 {
        format!("+{}", num(round2(n)))
    } else {
        num(round2(n))
    }
}

pub(crate) fn plural(n: usize) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}

/// A verdict for people: its emoji, when it has one, then its label.
pub(crate) fn badge(verdict: &Verdict) -> String {
    if verdict.emoji.is_empty() {
        verdict.label.clone()
    } else {
        format!("{} {}", verdict.emoji, verdict.label)
    }
}

/// The bounds of the verdicts in one line: `S < 100 · M < 300 · XL ≥ 300`.
pub(crate) fn verdict_bounds(verdicts: &[Verdict]) -> String {
    let mut parts = Vec::new();
    let mut previous = None;

    for verdict in verdicts {
        parts.push(match (verdict.below, previous) {
            (Some(below), _) => format!("{} < {}", verdict.label, num(below)),
            (None, Some(previous)) => format!("{} ≥ {}", verdict.label, num(previous)),
            (None, None) => verdict.label.clone(),
        });
        previous = verdict.below.or(previous);
    }

    parts.join(" · ")
}

/// Text for a markdown table cell: a `|` would start a new column.
pub(crate) fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}

/// `encodeURI`, then parentheses escaped so markdown cannot misread the link.
pub(crate) fn encode_uri(path: &str) -> String {
    let mut out = String::new();

    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b";,/?:@&=+$-_.!~*'#".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_print_without_float_noise() {
        assert_eq!(num(4.0), "4");
        assert_eq!(num(-0.0), "0");
        assert_eq!(num(0.8), "0.8");
        assert_eq!(signed(3.0), "+3");
        assert_eq!(json_num(4.0).to_string(), "4");
        assert_eq!(json_num(0.25).to_string(), "0.25");
        assert_eq!(
            json_num(0.175_182_481_751_824_83).to_string(),
            "0.17518248175182483"
        );
    }

    #[test]
    fn verdicts_print_with_their_bounds() {
        let verdict = |label: &str, emoji: &str, below| Verdict {
            label: label.to_owned(),
            emoji: emoji.to_owned(),
            below,
        };
        let verdicts = [verdict("ok", "", Some(10.0)), verdict("big", "🔴", None)];

        assert_eq!(verdict_bounds(&verdicts), "ok < 10 · big ≥ 10");
        assert_eq!(badge(&verdicts[0]), "ok");
        assert_eq!(badge(&verdicts[1]), "🔴 big");
    }

    #[test]
    fn a_pipe_does_not_split_a_table_cell() {
        assert_eq!(cell("\"a | b\""), "\"a \\| b\"");
    }

    #[test]
    fn links_escape_like_encode_uri_plus_parentheses() {
        assert_eq!(
            encode_uri("app/(main)/ä b.ts"),
            "app/%28main%29/%C3%A4%20b.ts"
        );
    }
}
