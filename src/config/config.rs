// src/config/config.rs
use serde::{Deserialize, Serialize};
use serde_json::{self, Error, Value};
use std::{
    env,
    fs::{self},
    io::{self, BufWriter},
    path::{Path, PathBuf},
};
use std::{fs::File, io::BufReader};

use crate::{
    SEM_VER,
    config::credentials::{AllowedCredentials, CredentialStore, load_credentials},
    errors::config::ConfigError,
    storage::vendor::Vendors,
};

#[derive(Serialize, Deserialize)]
pub struct Config {
    version: String,
    preferred_provider: Vendors,
    credentials: CredentialStore,
}

impl Config {
    pub fn new(credentials: CredentialStore) -> Self {
        Self {
            version: String::from(SEM_VER),
            preferred_provider: Vendors::R2,
            credentials,
        }
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn preferred_provider(&self) -> &Vendors {
        &self.preferred_provider
    }

    pub fn credentials(&self) -> &CredentialStore {
        &self.credentials
    }
}

pub fn get_config_path() -> PathBuf {
    dirs::config_dir()
        .expect("failed to find config directory")
        .join("nsync")
}

// TODO: abstract away errors so all are returned
pub fn write_config(config_path: PathBuf, cfg: Config) -> Result<(), ConfigError> {
    let mut file_options = File::options();
    let file = file_options.write(true).truncate(true).open(config_path)?;
    let writer = BufWriter::new(file);
    serde_json::to_writer(writer, &cfg)?;

    Ok(())
}

// TODO: remove unwrap call
pub fn create_config_file_if_not_exists(cfg: Config) -> Result<(), io::Error> {
    let config_path = get_config_path();
    let exists = Path::exists(&config_path);

    if !exists {
        fs::create_dir(&config_path)?;
        write_config(config_path.join("config.json"), cfg).expect("failed to write config");
    }

    Ok(())
}

// TODO: abstract away errors so all are returned
pub fn parse_config(config_path: PathBuf) -> Result<Config, ConfigError> {
    let mut file_options = File::options();
    let file = file_options
        .read(true)
        .open(config_path.join("config.json"))?;
    let reader = BufReader::new(file);

    let config: Config = serde_json::from_reader(reader)?;

    Ok(config)
}

pub fn create_default_config(credentials: CredentialStore) -> Config {
    Config {
        version: SEM_VER.to_string(),
        preferred_provider: Vendors::R2,
        credentials,
    }
}
