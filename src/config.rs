use std::fs;
use std::fs::File;
use std::path::Path;

use serde::Deserialize;
use serde::Serialize;

use cmake_guru_lint::lint_config::LintConfig;

const CONFIG_FILE_NAME: &str = "cmake-guru.toml";

#[derive(Serialize, Deserialize, Default)]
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

pub(crate) fn find_cmake_guru_config_file(base_path: &Path) -> anyhow::Result<CmakeGuruConfig> {
    let mut directory: Option<&Path> =
        if base_path.is_file() { base_path.parent() } else { Some(base_path) };
    while let Some(dir) = directory {
        let config_path = dir.join(CONFIG_FILE_NAME);
        if config_path.exists() {
            return read_cmake_guru_config_file(&config_path);
        }
        directory = dir.parent();
    }
    Ok(CmakeGuruConfig::default())
}

pub(crate) fn read_cmake_guru_config_file(config_path: &Path) -> anyhow::Result<CmakeGuruConfig> {
    let content = fs::read_to_string(config_path)?;
    let config: CmakeGuruConfig = toml::from_str(&content)?;
    Ok(config)
}

pub(crate) fn dump_cmake_guru_default_config() -> anyhow::Result<()> {
    let _ = File::create(CONFIG_FILE_NAME)?;
    let default_config = CmakeGuruConfig::default();
    let content = toml::to_string_pretty(&default_config)?;
    fs::write(CONFIG_FILE_NAME, content)?;
    Ok(())
}
