use std::path::PathBuf;

use super::{default_config_path, AppConfig};

impl AppConfig {
    /// Directory for config-adjacent state such as the default local evidence
    /// index. Uses the loaded config file's directory, falling back to the
    /// default config path when this config was constructed programmatically.
    pub fn config_dir(&self) -> PathBuf {
        let path = self.config_path.clone().unwrap_or_else(default_config_path);
        path.parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), |parent| parent.to_path_buf())
    }
}
