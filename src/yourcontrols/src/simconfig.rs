use derive_more::{Display, From};
use log::error;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::{convert::AsRef, fs::File, io};

#[derive(From, Display)]
pub enum ConfigLoadError {
    FileError(io::Error),
    SerializeError(serde_json::Error),
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(default)]
pub struct Config {
    pub conn_timeout: u64,
    pub port: u16,
    pub ip: String,
    pub name: String,
    pub ui_dark_theme: bool,
    pub streamer_mode: bool,
    pub instructor_mode: bool,
    /// Write detailed synchronization messages to log.txt
    pub diagnostic_logging: bool,
    pub last_sim: String,
    pub last_aircraft: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: 25071,
            conn_timeout: 5,
            ip: String::new(),
            name: String::new(),
            ui_dark_theme: true,
            streamer_mode: false,
            instructor_mode: false,
            diagnostic_logging: false,
            last_sim: String::new(),
            last_aircraft: String::new(),
        }
    }
}

const CONFIG_FILENAME: &str = "config.json";
const MAX_TIMEOUT_SECONDS: u64 = 30;

impl Config {
    /// Replaces values that would stop the program from working
    pub fn sanitized(mut self) -> Self {
        if self.port == 0 {
            self.port = Self::default().port;
        }
        self.conn_timeout = self.conn_timeout.clamp(1, MAX_TIMEOUT_SECONDS);
        self.name = self
            .name
            .trim()
            .chars()
            .take(yourcontrols_net::MAX_NAME_LENGTH)
            .collect();
        self
    }

    fn write_to_file(&self, path: impl AsRef<std::path::Path>) -> Result<(), ConfigLoadError> {
        let data_string = serde_json::to_string_pretty(self)?;

        let mut file = File::create(path)?;
        file.write_all(data_string.as_bytes())?;

        Ok(())
    }

    fn read_from_file(filename: impl AsRef<std::path::Path>) -> Result<Self, ConfigLoadError> {
        let file = File::open(filename)?;

        let config = serde_json::from_reader(file)?;

        Ok(config)
    }

    pub fn read() -> Result<Self, ConfigLoadError> {
        Self::read_from_file(CONFIG_FILENAME)
    }

    pub fn write(&self) {
        if let Err(e) = self.write_to_file(CONFIG_FILENAME) {
            error!("Could not write configuration to file: {}", e);
        }
    }

    pub fn read_or_default() -> Self {
        match Self::read() {
            Ok(config) => config.sanitized(),
            Err(e) => {
                error!("Could not read configuration file, using default: {}", e);
                Self::default()
            }
        }
    }

    pub fn get_json_string(&self) -> String {
        serde_json::to_value(self).unwrap().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_save_and_load() {
        let path = std::env::temp_dir().join(format!("fs-config-{}.json", std::process::id()));
        let mut config = Config::default();
        config.name = "Pilot".to_string();
        config.diagnostic_logging = true;

        assert!(config.write_to_file(&path).is_ok());
        let loaded = Config::read_from_file(&path).ok().unwrap();
        std::fs::remove_file(&path).ok();

        assert_eq!(loaded.name, "Pilot");
        assert!(loaded.diagnostic_logging);
    }

    #[test]
    fn older_and_invalid_files_still_load() {
        let old: Config =
            serde_json::from_str(r#"{"port":0,"conn_timeout":900,"name":"  Old  "}"#).unwrap();
        let config = old.sanitized();

        assert_eq!(config.port, 25071);
        assert_eq!(config.conn_timeout, 30);
        assert_eq!(config.name, "Old");
        assert!(config.ui_dark_theme);
    }
}
