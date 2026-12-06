use s3::creds::error::CredentialsError;
use thiserror;

#[derive(Debug, thiserror::Error)]
pub enum CredError {
    #[error("s3 creds: {0}")]
    GenericCredentialError(#[from] CredentialsError), // ? auto-wraps io errors
}
