use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::PathBuf;

const DEFAULT_SCAN_DEPTH: usize = 3;
const DEFAULT_PROJECT_MARKERS: &[&str] = &[".git", ".jj"];

#[derive(Deserialize)]
pub struct Config {
    pub scan_paths: Vec<PathBuf>,
    pub scan_depth: Option<usize>,
    pub project_markers: Option<Vec<String>>,
}

impl Config {
    pub fn scan_depth(&self) -> usize {
        self.scan_depth.unwrap_or(DEFAULT_SCAN_DEPTH)
    }

    pub fn project_markers(&self) -> Vec<String> {
        self.project_markers.clone().unwrap_or_else(|| {
            DEFAULT_PROJECT_MARKERS
                .iter()
                .map(|s| s.to_string())
                .collect()
        })
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = dirs::home_dir()
            .context("Could not determine home directory")?
            .join(".config")
            .join("tuner")
            .join("config.toml");

        let contents = std::fs::read_to_string(&config_path)
            .with_context(|| {
                format!(
                    "Could not read config file at {}\n\nCreate it with:\n\n  mkdir -p ~/.config/tuner\n  cat > ~/.config/tuner/config.toml << 'EOF'\n  scan_paths = [\"~/projects\"]\n  EOF",
                    config_path.display()
                )
            })?;

        let mut config: Config = toml::from_str(&contents)
            .with_context(|| format!("Invalid config file at {}", config_path.display()))?;

        // Expand ~ in scan paths
        let home = dirs::home_dir().context("Could not determine home directory")?;
        for path in &mut config.scan_paths {
            if path.starts_with("~") {
                *path = home.join(path.strip_prefix("~").unwrap());
            }
        }

        if config.scan_depth() == 0 {
            anyhow::bail!("scan_depth must be at least 1");
        }

        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid_config() {
        let toml_str = r#"scan_paths = ["~/projects", "/opt/work"]"#;
        let config: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(config.scan_paths.len(), 2);
    }

    #[test]
    fn missing_scan_paths_errors() {
        let toml_str = r#"other_key = "value""#;
        let result: Result<Config, _> = toml::from_str(toml_str);
        assert!(result.is_err());
    }
}
