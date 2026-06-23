use crate::settings::AppConfig;
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct ConfigStore {
    path: PathBuf,
}

impl ConfigStore {
    pub fn new() -> Self {
        let path = std::env::var_os("XIAOHU_PET_CONFIG_DIR")
            .map(PathBuf::from)
            .map(|dir| dir.join("config.json"))
            .or_else(|| {
                ProjectDirs::from("", "", "PetApp")
                    .map(|dirs| dirs.config_dir().join("config.json"))
            })
            .unwrap_or_else(|| PathBuf::from("config.json"));
        Self { path }
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn load_or_default(&self) -> AppConfig {
        let Ok(raw) = fs::read_to_string(&self.path) else {
            let config = AppConfig::default();
            let _ = self.save(&config);
            return config;
        };

        match serde_json::from_str::<AppConfig>(&raw) {
            Ok(config) => config.sanitized(),
            Err(error) => {
                let backup = self.path.with_extension("json.invalid");
                if let Err(backup_error) = fs::copy(&self.path, &backup) {
                    eprintln!(
                        "config: invalid JSON ({error}); failed to back up {}: {backup_error}",
                        self.path.display()
                    );
                } else {
                    eprintln!(
                        "config: invalid JSON ({error}); backed up to {}",
                        backup.display()
                    );
                }
                let config = AppConfig::default();
                let _ = self.save(&config);
                config
            }
        }
    }

    pub fn save(&self, config: &AppConfig) -> anyhow::Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let raw = serde_json::to_string_pretty(&config.clone().sanitized())?;
        fs::write(&self.path, raw)?;
        Ok(())
    }

    pub fn reset(&self) -> AppConfig {
        let config = AppConfig::default();
        let _ = self.save(&config);
        config
    }
}

impl Default for ConfigStore {
    fn default() -> Self {
        Self::new()
    }
}
