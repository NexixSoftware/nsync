// src/config/config.rs
use serde::{Deserialize, Serialize};
use serde_json::{self, Error, Value};
use std::{
    env,
    fs::{self},
    io,
    path::{Path, PathBuf},
};
use std::{fs::File, io::BufReader};

use crate::{config::credentials::AllowedCredentials, storage::vendor::Vendors};

#[cfg(target_os = "linux")]
const CONFIG_PATH: &str = ".config/nsync";
#[cfg(target_os = "windows")]
const CONFIG_PATH: &str = "Program Files\\nsync";
// TODO: macOS target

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
    }

    let owned_cfg = full_config_path.to_owned();
    Ok(owned_cfg)
}

#[derive(Serialize, Deserialize)]
pub struct Config {
    version: String,
    preferred_provider: Vendors,
    credentials: AllowedCredentials,
}

// TODO: finish defining config
fn config() -> Result<Value, Error> {
    let config: Config = Config {
        version: String::from("0.0.1-prealpha"),
        preferred_provider: Vendors::R2,
        credentials: AllowedCredentials::Env,
    };

    serde_json::to_value(config)
}

// TODO: parse config into struct & return it to main
pub fn parse_config(config_path: PathBuf) -> Result<Config, Error> {
    let mut file_options = File::options();
    let file = file_options.read(true).open(config_path).unwrap();
    let reader = BufReader::new(file);

    let config: Config = serde_json::from_reader(reader)?;

    Ok(config)
}
