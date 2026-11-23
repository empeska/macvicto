use serde::Deserialize;
use std::{collections::HashMap, env, path::PathBuf, path::Path};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub app: AppConfig,
    pub network: NetworkConfig,
    pub services: HashMap<String, ServiceConfig>,
    pub rss: RssConfig,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    pub log_level: String,
    pub data_dir: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetworkConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceConfig {
    pub host: String,
    pub port: u16,
    pub user: Option<String>,
    pub token: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RssConfig {
    pub poll_interval: u64,
    pub feeds: Vec<RssFeedConfig>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RssFeedConfig {
    pub name: String,
    pub url: String,
}

impl Config {

    // Szukanie pliku config
    fn find_config_file() -> Option<PathBuf> {
        let env_key = "MACVICTO_CONFIG";
        let mut path: Option<String> = None;
        let mut errors = Vec::new();

        // Sprawdz xdg
        // Sprawdz env vars
        match env::var(env_key) {
            Ok(v) => path = Some(v),
            Err(env::VarError::NotPresent) => {
                errors.push(String::from("Nie znaleziono w {env_key}"));
            },
            Err(env::VarError::NotUnicode(_)) => {
                errors.push(String::from("Błąd odczytu w {env_key}"));
            }
        };

        // Sprawdz command line
        // Trzeba zrobic biblioteke do szukania konkretnych argumentów i ich wartości
        //unimplemented!();

        path.map(|s| PathBuf::from(s))
    }


    // Ladowanie configu
    fn load_config(cfg_path: &Path) {
        unimplemented!()
    }
    // Budowa configu
    pub fn build() -> Self {
        unimplemented!()
    }
}


// Testy modułu config
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unknown_fields() {
        let toml = r#"
            [app]
            unknown = true
        "#;

        assert!(toml::from_str::<Config>(toml).is_err());
    }

    
    #[test]
    fn example_config_is_valid() {
        let contents = include_str!("../macvicto.example.toml");

        let result = toml::from_str::<Config>(contents);

        assert!(
            result.is_ok(),
            "Example config is invalid: {:?}",
            result.err()
        );
    }
}
