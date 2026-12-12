use thiserror;

#[derive(Debug, thiserror::Error)]
pub enum NSyncError {
    #[error("r2 error: {0}")]
    R2Controller(#[from] R2ControllerError),
}

#[derive(Debug, thiserror::Error)]
pub enum R2ControllerError {
    #[error("missing account id")]
    MissingAccountID,
    #[error("missing bucket name")]
    MissingBucketName,
    #[error("invalid region")]
    InvalidRegion,
}
