use std::fs;
use std::fs::File;

use serde::Deserialize;
use serde::Serialize;

use cmake_guru_lint::lint_config::LintConfig;

#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct CmakeGuruConfig {
    linter: LintConfig,
}

impl CmakeGuruConfig {
    #[allow(unused)]
    pub fn linter_config(&self) -> &LintConfig {
        &self.linter
    }
}

pub(crate) fn write_cmake_guru_default_config() -> anyhow::Result<()> {
    const CONFIG_FILE_NAME: &str = "cmake-guru.toml";
    let _ = File::create(CONFIG_FILE_NAME)?;
    let default_config = CmakeGuruConfig::default();
    let content = toml::to_string_pretty(&default_config)?;
    fs::write(CONFIG_FILE_NAME, content)?;
    Ok(())
}
