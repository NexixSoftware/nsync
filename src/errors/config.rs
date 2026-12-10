use std::{io};

use thiserror;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("io: {0}")]
    GenericIO(#[from] io::Error), // ? auto-wraps io errors
    #[error("json: {0}")]
    JSONError(#[from] serde_json::Error)
}
