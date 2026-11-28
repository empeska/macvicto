use serde::Deserialize;
use std::{
    collections::HashMap,
    env,
    fs::File,
    io::Error,
    io::Read,
    option::Option,
    path::{Path, PathBuf},
};

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub app: AppConfig,
    pub network: NetworkConfig,
    pub services: HashMap<String, ServiceConfig>,
    pub rss: RssConfig,
}

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    pub log_level: String,
    pub data_dir: String,
}

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct NetworkConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ServiceConfig {
    pub host: String,
    pub port: u16,
    pub user: Option<String>,
    pub token: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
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
    // Tworzy liste sciezek do sprawdzenia i szuka w nich pliku konfiguracyjnego
    // Refactor aby bylo tylko jedno wyjscie i wiadomosc
    fn find_config_file_path() -> Option<PathBuf> {
        let env_key = "MACVICTO_CONFIG";
        let default_cfg_name = "macvicto.toml";
        let mut path: Option<String> = None;
        let mut errors = Vec::new();

        // Sprawdz command line
        // Trzeba zrobic biblioteke do szukania konkretnych argumentów i ich wartości
        //unimplemented!();

        // Sprawdza env var i przypisuje
        let var = match env::var(env_key) {
            Ok(v) => {
                Some(PathBuf::from(v)) // Zwraca znalezione
            }
            Err(env::VarError::NotPresent) => {
                errors.push(String::from("Nie znaleziono klucza {env_key}"));
                eprintln!("<6>Nie znaleziono klucza {env_key}");
                None
            }
            Err(env::VarError::NotUnicode(_)) => {
                errors.push(String::from("Błąd odczytu w {env_key}"));
                eprintln!("<5>Błąd odczytu zmiennej {env_key}");
                None
            }
        };
        eprintln!("<6>Nie znaleziono configu w zmiennych środowiska");

        // Zwraca scieżkę jeżeli plik się otwiera
        if let Some(path) = var {
            if let Ok(_file) = File::open(&path) {
                return Some(path);
            } else {
                eprintln!("<4>Błąd otwarcia pliku {}", path.display());
            }
        }

        // Zwroc defaultowy config albo nic
        Config::find_default_config_path()
    }

    fn find_default_config_path() -> Option<PathBuf> {
        // TODO: Zaimplementowac szukanie po katalogach zdefiniowanych w XDG
        //let xdg_dirs_vars = [
        //"XDG_CONFIG_HOME",
        //];

        // Definiuje defaultowe sciezki i zwraca pierwszą co istnieje
        let default_cfg_paths = [
            "/etc/macvicto/macvicto.toml",
            "./macvicto.toml",
            "./macvicto.example.toml",
        ];
        default_cfg_paths
            .iter()
            .map(Path::new)
            .find_map(|p| match p.try_exists() {
                Ok(true) => Some(p.to_path_buf()),
                Ok(false) => None,
                Err(_) => None,
            })
    }

    // Ladowanie configu
    fn read_config(cfg_path: &Path) -> Result<String, Error> {
        // Załaduj plik
        let mut cfg_file: File = File::open(cfg_path)?;
        let mut cfg_content = String::new();
        cfg_file.read_to_string(&mut cfg_content)?;
        Ok(cfg_content)
    }

    fn load_config(config: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let config = toml::from_str(config)?;
        Ok(config)
    }

    // Budowa configu
    pub fn build() -> Self {
        let config: Config;
        let config_path = Self::find_config_file_path().expect("Nie znaleziono configu:");
        let config_contents =
            Self::read_config(config_path.as_path()).expect("Błąd w odczycie configu:");
        config = Self::load_config(config_contents.as_str()).expect("Błąd ładowania configu:");
        config
    }
}

// Testy modułu config
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_config() {
        let config: Config = Config::build();
    }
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
    //#[test]
    //fn cfg_file_no_key() {
    //unsafe {
    //env::remove_var("MACVICTO_CONFIG");
    //assert_eq!(Config::find_config_file_path().is_some(), false)
    //}
    //}

    //#[test]
    //fn cfg_file_nonexistant() {
    //assert_eq!(change_env_find_cfg_file("/this/path/does/not/exist"), false)
    //}

    //fn change_env_find_cfg_file(val: &str) -> bool {
    //unsafe {
    //env::set_var("MACVICTO_CONFIG", val);
    ////check_find_config_file();
    //Config::find_config_file_path().is_some()
    //}
    //}

    fn check_find_config_file() {
        match Config::find_config_file_path() {
            Some(p) => println!("Znaleziono {}", p.display()),
            None => println!("Nie znaleziono"),
        }
    }
}
