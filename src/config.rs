use serde::Deserialize;
use std::fs;
use once_cell::sync::Lazy;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub epsilon: String,
    pub space: String,
}

impl Config {
    pub fn load() -> Self {
        let contents = fs::read_to_string("config.toml")
            .expect("Не удалось прочитать config.toml");
        toml::from_str(&contents).expect("Ошибка парсинга TOML")
    }

    pub fn _special_terminals(&self) -> [&str; 2] {
        [&self.epsilon, &self.space]
    }

    pub fn is_special(&self, s: &str) -> bool {
        s == self.epsilon || s == self.space
    }
}

// Глобальный экземпляр (инициализируется при первом обращении)
pub static CONFIG: Lazy<Config> = Lazy::new(Config::load);