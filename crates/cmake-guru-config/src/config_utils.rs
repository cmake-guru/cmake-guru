use std::fs;
use std::fs::File;
use std::path::Path;

use crate::config::CmakeGuruConfig;

const CONFIG_FILE_NAME: &str = "cmake-guru.toml";

pub fn find_cmake_guru_config_file(base_path: &Path) -> anyhow::Result<CmakeGuruConfig> {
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

pub fn read_cmake_guru_config_file(config_path: &Path) -> anyhow::Result<CmakeGuruConfig> {
    let content = fs::read_to_string(config_path)?;
    let config: CmakeGuruConfig = toml::from_str(&content)?;
    Ok(config)
}

pub fn dump_cmake_guru_default_config() -> anyhow::Result<()> {
    let _ = File::create(CONFIG_FILE_NAME)?;
    let default_config = CmakeGuruConfig::default();
    let content = toml::to_string_pretty(&default_config)?;
    fs::write(CONFIG_FILE_NAME, content)?;
    Ok(())
}
