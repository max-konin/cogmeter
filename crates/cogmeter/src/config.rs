//! Scoring policy, read from `cogmeter.toml`. Every key is optional; unknown keys
//! are errors, so a typo cannot silently fall back to a default.

use std::{fs, path::Path};

use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Receivers whose calls are not counted: `logger.info(...)`,
    /// `this.logger.info(...)`. Empty by default.
    pub side_effect_receivers: Vec<String>,
    /// Paths that are never scored: generated code, migrations and the like.
    /// Empty by default.
    pub exclude: Vec<Pattern>,
    /// Paths of test files: left out of a report unless tests are asked for.
    pub tests: Vec<Pattern>,
    pub weights: Weights,
    pub nesting: Nesting,
    pub thresholds: Thresholds,
    pub priority: Priority,
    /// Size verdicts for a total score, smallest first.
    pub verdict: Vec<Verdict>,
    /// Path-based risk tags. Empty by default.
    pub risk: Vec<RiskRule>,
}

/// A regular expression over a repo path, compiled when the policy is read.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Pattern(Regex);

impl TryFrom<String> for Pattern {
    type Error = regex::Error;

    fn try_from(pattern: String) -> Result<Self, Self::Error> {
        Regex::new(&pattern).map(Self)
    }
}

impl From<Pattern> for String {
    fn from(pattern: Pattern) -> Self {
        pattern.0.as_str().to_owned()
    }
}

impl PartialEq for Pattern {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_str() == other.0.as_str()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Branch,
    Loop,
    Exception,
    Suspend,
    Logical,
    Assignment,
    Call,
    ReturnValue,
    Declarative,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Weights {
    pub branch: f64,
    pub r#loop: f64,
    pub exception: f64,
    pub suspend: f64,
    pub logical: f64,
    pub assignment: f64,
    pub call: f64,
    pub return_value: f64,
    pub declarative: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Nesting {
    /// Categories whose weight is multiplied by (1 + depth).
    pub multiply: Vec<Category>,
    /// Arguments of map/filter/reduce… sit one nesting level deeper.
    pub hof_callbacks: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Thresholds {
    /// A function is a hotspot when its score or its delta reaches this.
    pub hotspot: f64,
    /// A file is heavy when its impact or its changed lines score this much.
    pub heavy: f64,
    /// A file that removes this much impact is a refactor worth a look.
    pub refactor: f64,
}

/// What raises a file in the review order, on top of its score.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Priority {
    /// Added for a file with a heavy impact (`thresholds.heavy`).
    pub heavy: f64,
}

/// One size verdict: a total below `below` gets `label`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verdict {
    pub label: String,
    /// Shown before the label in the report. Optional.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub emoji: String,
    /// The upper bound. Only the last verdict has none: it takes the rest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiskRule {
    pub tag: String,
    pub weight: f64,
    pub pattern: String,
    #[serde(default = "yes")]
    pub ignore_case: bool,
}

fn yes() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        let verdict = |label: &str, emoji: &str, below| Verdict {
            label: label.to_owned(),
            emoji: emoji.to_owned(),
            below,
        };

        Self {
            side_effect_receivers: Vec::new(),
            exclude: Vec::new(),
            // `foo.spec.ts`, `foo.test.tsx`, `foo_test.go`, `foo_spec.rb`; the files
            // of a `tests`, `test` or `spec` folder; `test_foo.py`.
            tests: [
                r"[._](spec|test)\b",
                "(^|/)(__tests__|tests?|spec)/",
                "(^|/)test_",
            ]
            .iter()
            .filter_map(|pattern| Pattern::try_from((*pattern).to_owned()).ok())
            .collect(),
            weights: Weights::default(),
            nesting: Nesting::default(),
            thresholds: Thresholds::default(),
            priority: Priority::default(),
            verdict: vec![
                verdict("S", "🟢", Some(100.0)),
                verdict("M", "🟡", Some(300.0)),
                verdict("L", "🟠", Some(450.0)),
                verdict("XL", "🔴", None),
            ],
            risk: Vec::new(),
        }
    }
}

impl Default for Weights {
    fn default() -> Self {
        Self {
            branch: 1.0,
            r#loop: 1.0,
            exception: 1.0,
            suspend: 1.0,
            logical: 1.0,
            assignment: 1.0,
            call: 1.0,
            return_value: 1.0,
            declarative: 1.0,
        }
    }
}

impl Category {
    /// The name used in the policy file.
    pub fn name(self) -> &'static str {
        match self {
            Self::Branch => "branch",
            Self::Loop => "loop",
            Self::Exception => "exception",
            Self::Suspend => "suspend",
            Self::Logical => "logical",
            Self::Assignment => "assignment",
            Self::Call => "call",
            Self::ReturnValue => "return_value",
            Self::Declarative => "declarative",
        }
    }

    pub const ALL: [Self; 9] = [
        Self::Branch,
        Self::Loop,
        Self::Exception,
        Self::Suspend,
        Self::Logical,
        Self::Assignment,
        Self::Call,
        Self::ReturnValue,
        Self::Declarative,
    ];
}

impl Default for Nesting {
    fn default() -> Self {
        Self {
            multiply: Category::ALL.to_vec(),
            hof_callbacks: true,
        }
    }
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            hotspot: 60.0,
            heavy: 80.0,
            refactor: -40.0,
        }
    }
}

impl Default for Priority {
    fn default() -> Self {
        Self { heavy: 20.0 }
    }
}

impl Weights {
    pub fn of(&self, category: Category) -> f64 {
        match category {
            Category::Branch => self.branch,
            Category::Loop => self.r#loop,
            Category::Exception => self.exception,
            Category::Suspend => self.suspend,
            Category::Logical => self.logical,
            Category::Assignment => self.assignment,
            Category::Call => self.call,
            Category::ReturnValue => self.return_value,
            Category::Declarative => self.declarative,
        }
    }
}

impl RiskRule {
    fn regex(&self) -> Result<Regex, regex::Error> {
        RegexBuilder::new(&self.pattern)
            .case_insensitive(self.ignore_case)
            .build()
    }
}

impl Config {
    /// Parse and validate a policy. Errors name the offending key.
    pub fn from_toml(text: &str) -> Result<Self, String> {
        let config: Self = toml::from_str(text).map_err(|error| error.to_string())?;

        config.validate()?;
        Ok(config)
    }

    /// The policy for a repo: `explicit` when given (it must exist), else
    /// `<repo_root>/cogmeter.toml` when present, else the defaults.
    pub fn load(repo_root: &Path, explicit: Option<&Path>) -> Result<Self, String> {
        let path = explicit.map_or_else(|| repo_root.join("cogmeter.toml"), Path::to_path_buf);

        if explicit.is_none() && !path.exists() {
            return Ok(Self::default());
        }

        let text =
            fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;

        Self::from_toml(&text).map_err(|error| format!("{}: {error}", path.display()))
    }

    /// What one occurrence of `category` at `depth` adds to a score.
    pub fn score(&self, category: Category, depth: u32) -> f64 {
        let weight = self.weights.of(category);

        if self.nesting.multiply.contains(&category) {
            weight * f64::from(1 + depth)
        } else {
            weight
        }
    }

    /// The size verdict for a total score.
    pub fn verdict_of(&self, score: f64) -> &Verdict {
        let fits = |v: &&Verdict| v.below.is_none_or(|below| score < below);

        // `validate` leaves the last verdict without a bound, so one always fits.
        self.verdict
            .iter()
            .find(fits)
            .unwrap_or_else(|| &self.verdict[self.verdict.len() - 1])
    }

    /// Whether the policy keeps `path` out of every report.
    pub fn is_excluded(&self, path: &str) -> bool {
        self.exclude.iter().any(|pattern| pattern.0.is_match(path))
    }

    pub fn is_test(&self, path: &str) -> bool {
        self.tests.iter().any(|pattern| pattern.0.is_match(path))
    }

    /// Risk rules whose pattern matches `path`.
    pub fn risk_tags(&self, path: &str) -> Vec<&RiskRule> {
        self.risk
            .iter()
            .filter(|rule| rule.regex().is_ok_and(|re| re.is_match(path)))
            .collect()
    }

    fn validate(&self) -> Result<(), String> {
        for category in Category::ALL {
            let weight = self.weights.of(category);
            let key = format!("weights.{}", category.name());

            finite(weight, &key)?;

            if weight < 0.0 {
                return Err(format!("{key} must not be negative"));
            }
        }

        finite(self.thresholds.hotspot, "thresholds.hotspot")?;
        finite(self.thresholds.heavy, "thresholds.heavy")?;
        finite(self.thresholds.refactor, "thresholds.refactor")?;

        // Above zero, every file that adds a little would be named a refactor.
        if self.thresholds.refactor > 0.0 {
            return Err("thresholds.refactor must not be positive".to_owned());
        }

        finite(self.priority.heavy, "priority.heavy")?;
        self.validate_verdicts()?;

        for (i, rule) in self.risk.iter().enumerate() {
            if rule.tag.is_empty() {
                return Err(format!("risk[{i}].tag must not be empty"));
            }

            finite(rule.weight, &format!("risk[{i}].weight"))?;
            rule.regex().map_err(|error| {
                format!("risk[{i}].pattern is not a valid regular expression: {error}")
            })?;
        }

        Ok(())
    }
}

impl Config {
    fn validate_verdicts(&self) -> Result<(), String> {
        let Some(last) = self.verdict.len().checked_sub(1) else {
            return Err("verdict must have at least one [[verdict]]".to_owned());
        };
        let mut previous: Option<f64> = None;

        for (i, verdict) in self.verdict.iter().enumerate() {
            if verdict.label.is_empty() {
                return Err(format!("verdict[{i}].label must not be empty"));
            }

            if self.verdict[..i].iter().any(|v| v.label == verdict.label) {
                return Err(format!("verdict[{i}].label repeats {:?}", verdict.label));
            }

            previous = checked_bound(i, verdict.below, i == last, previous)?;
        }

        Ok(())
    }
}

/// The bound of verdict `i` when it is in order: every verdict but the last
/// has one, above the `previous`. Returns the bound to compare the next with.
fn checked_bound(
    i: usize,
    below: Option<f64>,
    is_last: bool,
    previous: Option<f64>,
) -> Result<Option<f64>, String> {
    match (below, is_last) {
        (None, true) => Ok(previous),
        (None, false) => Err(format!(
            "verdict[{i}].below is missing: only the last verdict has no bound"
        )),
        (Some(_), true) => Err(format!(
            "verdict[{i}].below must not be set: the last verdict takes the rest"
        )),
        (Some(below), false) => {
            finite(below, &format!("verdict[{i}].below"))?;

            if previous.is_some_and(|p| below <= p) {
                return Err(format!(
                    "verdict[{i}].below must be above the one before it"
                ));
            }

            Ok(Some(below))
        }
    }
}

fn finite(value: f64, key: &str) -> Result<(), String> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(format!("{key} must be a finite number"))
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::*;

    #[test]
    fn example_config_differs_from_defaults_only_in_lists() {
        let text = include_str!("../../../cogmeter.example.toml");
        let mut example = Config::from_toml(text).unwrap();

        assert!(!example.side_effect_receivers.is_empty());
        example.side_effect_receivers.clear();
        assert!(!example.exclude.is_empty());
        example.exclude.clear();
        assert_eq!(example, Config::default());
    }

    #[test]
    fn partial_config_keeps_other_defaults() {
        let config = Config::from_toml("[weights]\ncall = 0\n").unwrap();

        assert_eq!(
            config.weights,
            Weights {
                call: 0.0,
                ..Weights::default()
            }
        );
        assert_eq!(config.thresholds, Thresholds::default());
    }

    #[test]
    fn unknown_keys_are_rejected() {
        assert!(Config::from_toml("[weights]\ncalls = 0\n").is_err());
        assert!(Config::from_toml("[nesting]\nmultiply = [\"nope\"]\n").is_err());
    }

    #[test]
    fn bad_values_are_rejected() {
        let error = |text: &str| Config::from_toml(text).unwrap_err();

        assert!(error("[weights]\ncall = -1\n").contains("weights.call must not be negative"));
        assert!(error("[weights]\ncall = nan\n").contains("weights.call must be a finite number"));
        assert!(error("[thresholds]\nrefactor = 40\n")
            .contains("thresholds.refactor must not be positive"));
        assert!(
            error("[[risk]]\ntag = \"a\"\nweight = 1\npattern = \"(\"\n")
                .contains("risk[0].pattern")
        );
        assert!(
            error("[[risk]]\ntag = \"\"\nweight = 1\npattern = \"a\"\n").contains("risk[0].tag")
        );
    }

    fn verdicts(bounds: &[(&str, Option<f64>)]) -> String {
        let mut policy = String::new();

        for (label, below) in bounds {
            let _ = writeln!(policy, "[[verdict]]\nlabel = \"{label}\"");
            if let Some(below) = below {
                let _ = writeln!(policy, "below = {below}");
            }
        }

        policy
    }

    #[test]
    fn verdicts_are_the_policy_s_own_labels_and_bounds() {
        let policy = verdicts(&[("ok", Some(10.0)), ("split it", None)]);
        let config = Config::from_toml(&policy).unwrap();
        let labels: Vec<&str> = [0.0, 9.99, 10.0, 500.0]
            .iter()
            .map(|&score| config.verdict_of(score).label.as_str())
            .collect();

        assert_eq!(labels, ["ok", "ok", "split it", "split it"]);

        let defaults = Config::default();
        let labels: Vec<&str> = [99.0, 100.0, 300.0, 450.0]
            .iter()
            .map(|&score| defaults.verdict_of(score).label.as_str())
            .collect();

        assert_eq!(labels, ["S", "M", "L", "XL"]);
    }

    #[test]
    fn bad_verdicts_are_rejected() {
        let error =
            |bounds: &[(&str, Option<f64>)]| Config::from_toml(&verdicts(bounds)).unwrap_err();

        assert!(error(&[("a", Some(3.0)), ("b", Some(2.0)), ("c", None)])
            .contains("verdict[1].below must be above"));
        assert!(error(&[("a", None), ("b", None)]).contains("verdict[0].below is missing"));
        assert!(error(&[("a", Some(1.0))]).contains("verdict[0].below must not be set"));
        assert!(error(&[("a", Some(1.0)), ("a", None)]).contains("verdict[1].label repeats"));
        assert!(error(&[("", None)]).contains("verdict[0].label must not be empty"));
        assert!(Config::from_toml("verdict = []\n")
            .unwrap_err()
            .contains("at least one"));
        // The old key is an unknown key now, not a silent default.
        assert!(Config::from_toml("[thresholds]\nverdict = [1, 2, 3]\n").is_err());
    }

    #[test]
    fn paths_are_excluded_and_tests_named_by_the_policy() {
        let config = Config::from_toml("exclude = ['/migrations/', '\\.gen\\.']\n").unwrap();

        assert!(config.is_excluded("db/migrations/001.ts"));
        assert!(config.is_excluded("src/api.gen.ts"));
        assert!(!config.is_excluded("src/api.ts"));

        assert!(config.is_test("src/user.service.spec.ts"));
        assert!(config.is_test("pkg/user_test.go"));
        assert!(!config.is_test("src/latest.ts"));
        assert!(!config.is_test("src/testing.ts"));

        let own = Config::from_toml("tests = ['^tests/']\n").unwrap();

        assert!(own.is_test("tests/user.rs"));
        assert!(!own.is_test("src/user.spec.ts"));
        assert!(Config::from_toml("exclude = ['(']\n").is_err());
    }

    #[test]
    fn risk_rules_match_paths() {
        let config =
            Config::from_toml("[[risk]]\ntag = \"auth\"\nweight = 0.5\npattern = \"(^|/)auth\"\n")
                .unwrap();

        assert_eq!(config.risk_tags("src/Auth/login.ts").len(), 1);
        assert!(config.risk_tags("src/oauthx.ts").is_empty());
    }

    #[test]
    #[expect(clippy::float_cmp, reason = "integers and halves are exact in f64")]
    fn depth_multiplies_the_listed_categories_only() {
        let config = Config::from_toml(
            "[weights]\ncall = 0.5\nbranch = 2\n[nesting]\nmultiply = [\"branch\"]\n",
        )
        .unwrap();
        let scores = [
            config.score(Category::Branch, 0),
            config.score(Category::Branch, 2),
            config.score(Category::Call, 3),
        ];

        assert_eq!(scores, [2.0, 6.0, 0.5]);
    }

    #[test]
    #[expect(clippy::float_cmp, reason = "integers and halves are exact in f64")]
    fn a_zero_weight_drops_the_category() {
        let config = Config::from_toml("[weights]\ncall = 0\n").unwrap();
        let scores = [
            config.score(Category::Call, 4),
            config.score(Category::Loop, 1),
        ];

        assert_eq!(scores, [0.0, 2.0]);
    }
}
