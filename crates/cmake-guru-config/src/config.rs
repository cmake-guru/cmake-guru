use serde::Deserialize;
use serde::Serialize;

use crate::lint_config::LintConfig;

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(deny_unknown_fields)]
pub struct CmakeGuruConfig {
    #[serde(default)]
    linter: LintConfig,
}

impl CmakeGuruConfig {
    pub fn linter_config(&self) -> &LintConfig {
        &self.linter
    }
}
