use std::fmt;

use serde::Deserialize;
use serde::Serialize;

#[derive(Default, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NameStyle {
    #[default]
    #[serde(alias = "ignore")]
    Ignore,
    #[serde(alias = "upcase", alias = "upper_case")]
    Upper,
    #[serde(alias = "lowercase", alias = "lower_case")]
    Lower,
}

impl NameStyle {
    pub fn is_matches_styles(&self, text: &String) -> bool {
        match self {
            NameStyle::Ignore => true,
            NameStyle::Upper => text.eq(&text.to_uppercase()),
            NameStyle::Lower => text.eq(&text.to_lowercase()),
        }
    }
}

impl fmt::Display for NameStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            NameStyle::Ignore => "none",
            NameStyle::Upper => "upper_case",
            NameStyle::Lower => "lower_case",
        };
        f.write_str(name)
    }
}
