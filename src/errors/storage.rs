use thiserror;

use crate::errors::creds::CredError;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("read: {0}")]
    Read(#[from] std::io::Error), // ? auto-wraps io errors
    #[error("s3: {0}")]
    S3(#[from] s3::error::S3Error), // ? auto-wraps s3 errors
    #[error("etag precondition failed")]
    PreconditionFailed,
    #[error("part too small ({0} bytes)")]
    PartTooSmall(usize),
    #[error("credentials: {0}")]
    Credentials(#[from] CredError),
    #[error("invalid path: {0}")]
    InvalidPath(String),
    #[error("http error")]
    HttpError(#[from] HttpErrorCodes),
}

#[derive(Debug, thiserror::Error)]
pub enum HttpErrorCodes {
    #[error("400 Bad Request")]
    C400,
    #[error("401 Unauthorized")]
    C401,
    #[error("402 Payment Required")]
    C402,
    #[error("403 Forbidden")]
    C403,
    #[error("404 Not Found")]
    C404,
    #[error("405 Method Not Allowed")]
    C405,
    #[error("406 Not Acceptable")]
    C406,
    #[error("407 Proxy Authentication Required")]
    C407,
    #[error("408 Request Timeout")]
    C408,
    #[error("415 Unsupported Media Type")]
    C415,
    #[error("451 Unavailable For Legal Reasons")]
    C451,
    #[error("500 Internal Server Error")]
    C500,
    #[error("501 Not Implemented")]
    C501,
    #[error("502 Bad Gateway")]
    C502,
    #[error("503 Service Unavailable")]
    C503,
    #[error("504 Gateway Timeout")]
    C504,
    #[error("507 Insufficient Storage")]
    C507,
    #[error("unknown http error: {0}")]
    Other(u16),
}
