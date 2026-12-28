use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

const CONFIG_DIR_NAME: &str = "ssht";
const CONFIG_FILE_NAME: &str = "config.toml";

#[derive(Debug, Serialize, Deserialize)]
pub struct SavedCommand {
    pub program: String,
    pub args: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Config {
    pub commands: HashMap<String, SavedCommand>,
}

impl Config {
    pub fn config_path() -> PathBuf {
        dirs::config_dir()
            .expect("Could not find config directory")
            .join(CONFIG_DIR_NAME)
            .join(CONFIG_FILE_NAME)
    }

    pub fn load() -> Self {
        let path = Self::config_path();

        let Ok(contents) = fs::read_to_string(path) else {
            return Config::default();
        };

        toml::from_str(&contents).unwrap_or_default()
    }

    pub fn save(&self) {
        let path = Self::config_path();

        fs::create_dir_all(path.parent().unwrap())
            .expect("Could not create config directory");

        let contents = toml::to_string_pretty(self)
            .expect("Could not serialize config");

        fs::write(path, contents)
            .expect("Could not write config file");
    }
}
