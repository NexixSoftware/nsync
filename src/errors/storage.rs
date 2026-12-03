use thiserror;

use crate::errors::creds::CredError;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("read: {0}")]
    Read(#[from] std::io::Error), // ? auto-wraps io errors
    #[error("s3: {0}")]
    S3(#[from] s3::error::S3Error), // ? auto-wraps s3 errors
    #[error("etag precondition failed")]
    PreconditionFailed, // semantic, raised by you
    #[error("part too small ({0} bytes)")]
    PartTooSmall(usize),
    #[error("credentials: {0}")]
    Credentials(#[from] CredError),
    #[error("invalid path: {0}")]
    InvalidPath(String),
}
