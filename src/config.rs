use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Deserialize, Serialize)]
pub struct Config {
    // Path to ignore file
    pub ignore_file: Option<String>,
    // Max depth to search for files
    pub max_depth: Option<u32>,
    // Minimum age of files to delete
    pub min_age: Option<String>,
    // Paths to delete
    pub delete_paths: Option<Vec<String>>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ignore_file: Some("~/.config/depclean/ignore".to_string()),
            max_depth: Some(10),
            min_age: None,
            delete_paths: Some(vec!["**/target/**".to_string(), "node_modules".to_string()]),
        }
    }
}

impl Config {
    pub fn load(config_path: Option<PathBuf>) -> Result<Self, Box<dyn std::error::Error>> {
        let path = match config_path {
            Some(p) => p,
            None => {
                let home = std::env::var("DEPCLEAN_HOME")
                    .map(PathBuf::from)
                    .ok()
                    .or_else(|| dirs::home_dir())
                    .ok_or("Could not find home directory")?;
                let config_dir = home.join(".config").join("depclean");
                if !config_dir.exists() {
                    fs::create_dir_all(&config_dir)?;
                }
                let p = config_dir.join("depclean.toml");
                if !p.exists() {
                    let default_config = Config::default();
                    let toml = toml::to_string(&default_config)?;
                    fs::write(&p, toml)?;
                }
                let ignore_p = config_dir.join("ignore");
                if !ignore_p.exists() {
                    fs::write(&ignore_p, "target/release/*.exe\n.git")?;
                }
                p
            }
        };

        let config_file = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&config_file)?;
        Ok(config)
    }
}
