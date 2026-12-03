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
    config::credentials::{AllowedCredentials, CredentialStore},
    storage::vendor::Vendors,
};

#[cfg(target_os = "linux")]
const CONFIG_PATH: &str = ".config/nsync";
#[cfg(target_os = "windows")]
const CONFIG_PATH: &str = "Program Files\\nsync";
// TODO: macOS target

#[derive(Serialize, Deserialize)]
pub struct Config {
    version: String,
    preferred_provider: Vendors,
    credentials: CredentialStore,
}

impl Config {
    pub fn new() -> Self {
        Self {
            version: String::from(SEM_VER),
            preferred_provider: Vendors::R2,
            credentials: None, // TODO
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

// TODO: remove unwrap call
pub fn create_config_path() -> Result<PathBuf, io::Error> {
    let format = &format!(
        "{}{}",
        env::home_dir().unwrap().display(),
        CONFIG_PATH.to_string()
    );
    let full_config_path = Path::new(&format);

    let exists = fs::exists(full_config_path)?;

    if !exists {
        fs::create_dir(full_config_path)?;
        write_config(full_config_path.to_path_buf()).expect("failed to write config");
    }

    let owned_cfg = full_config_path.to_owned();
    Ok(owned_cfg)
}

// TODO: abstract away errors so all are returned
pub fn write_config(config_path: PathBuf) -> Result<(), Error> {
    let cfg = Config::new();
    let mut file_options = File::options();
    let file = file_options
        .write(true)
        .truncate(true)
        .open(config_path)
        .unwrap();
    let writer = BufWriter::new(file);
    serde_json::to_writer(writer, &cfg).unwrap();

    Ok(())
}

// TODO: abstract away errors so all are returned
pub fn parse_config(config_path: PathBuf) -> Result<Config, Error> {
    let mut file_options = File::options();
    let file = file_options
        .read(true)
        .open(config_path.join("config.json"))
        .unwrap();
    let reader = BufReader::new(file);

    let config: Config = serde_json::from_reader(reader)?;

    Ok(config)
}
