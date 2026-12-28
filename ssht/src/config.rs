use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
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
    pub commands: BTreeMap<String, SavedCommand>,
}

impl Config {
    pub fn config_path() -> PathBuf {
        dirs::config_dir()
            .expect("Could not find config directory")
            .join(CONFIG_DIR_NAME)
            .join(CONFIG_FILE_NAME)
    }

    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let path = Self::config_path();

        match fs::read_to_string(path) {
            Ok(contents) => Ok(toml::from_str(&contents)?),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error.into()),
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let path = Self::config_path();

        fs::create_dir_all(path.parent().expect("Config path should have a parent"))?;

        let contents = toml::to_string_pretty(self)?;

        fs::write(path, contents)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn parses_saved_profiles_from_toml() {
        let config: Config = toml::from_str(
            r#"
                [commands.prod]
                program = "ssh"
                args = ["-p", "2222", "user@example.com"]
            "#,
        )
        .unwrap();

        assert_eq!(config.commands["prod"].program, "ssh");
        assert_eq!(
            config.commands["prod"].args,
            vec![
                "-p".to_owned(),
                "2222".to_owned(),
                "user@example.com".to_owned()
            ]
        );
    }
}
