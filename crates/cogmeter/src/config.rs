//! Scoring policy, read from `cogmeter.toml`. Same format and defaults as the
//! TypeScript reference implementation (`ts/src/config.mts`).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// `logger.info(...)`-style receivers whose calls are not counted. Empty by default.
    pub side_effect_receivers: Vec<String>,
    pub weights: Weights,
    pub nesting: Nesting,
    pub thresholds: Thresholds,
    /// Path-based risk tags. Empty by default.
    pub risk: Vec<RiskRule>,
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
    /// Callbacks of map/filter/reduce… add a nesting level.
    pub hof_callbacks: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Thresholds {
    /// Upper bounds of S, M, L; anything above the last is XL.
    pub verdict: [f64; 3],
    /// A function is a hotspot when its score or its delta reaches this.
    pub hotspot: f64,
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
            verdict: [100.0, 300.0, 450.0],
            hotspot: 60.0,
        }
    }
}

impl Config {
    pub fn from_toml(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_config_differs_from_defaults_only_in_lists() {
        let text = include_str!("../../../cogmeter.example.toml");
        let mut example = Config::from_toml(text).unwrap();
        assert!(!example.side_effect_receivers.is_empty());
        example.side_effect_receivers.clear();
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
}
