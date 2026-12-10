use s3::creds::error::CredentialsError;
use thiserror;

#[derive(Debug, thiserror::Error)]
pub enum CredError {
    #[error("s3 creds: {0}")]
    S3CredentialError(#[from] CredentialsError),
    #[error("invalid credentials")]
    InvalidCredentials,
    #[error("missing credentials")]
    MissingCredentials,
}
