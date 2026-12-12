use async_trait::async_trait;
use s3::Region;

use crate::errors::generic::{NSyncError, R2ControllerError};
use crate::{R2Controller, Vendors};
use std::path::Path;

use crate::config::config::Config;
use crate::config::credentials::{AllowedCredentials, CredentialStore};
use crate::errors::storage::StorageError;

#[async_trait]
pub trait StorageBackend: Send + Sync {
    fn classifier(&self, file_path: &Path) -> Result<bool, StorageError>;

    async fn upload(&self, file_path: &Path) -> Result<Option<[u8; 32]>, StorageError>; // multipart

    async fn put(&self, file_path: &Path) -> Result<[u8; 32], StorageError>; // small files

    async fn put_manifest(&self, m: serde_json::Value) -> Result<(), StorageError>; // manifest files

    async fn delete(&self) -> Result<(), StorageError>;

    async fn query(&self) -> Result<(), StorageError>;

    async fn list(&self) -> Result<(), StorageError>;
}

pub fn build_backend(conf: Config) -> Result<Box<dyn StorageBackend>, NSyncError> {
    let cred_store = conf.credentials();

    // TODO: fix this shit
    let region = match cred_store.s3_region {
        Some(region) => match region.as_str() {
            "R2EU" => Region::R2Eu {
                account_id: cred_store
                    .r2_account_id
                    .clone()
                    .ok_or(R2ControllerError::MissingAccountID)?,
            },
            _ => unreachable!(),
        },
        None => panic!(),
    };

    let backend = match conf.preferred_provider() {
        Vendors::R2 => R2Controller {
            account_id: cred_store
                .r2_account_id
                .clone()
                .ok_or(R2ControllerError::MissingAccountID)?,
            bucket_name: cred_store
                .r2_bucket_id
                .clone()
                .ok_or(R2ControllerError::MissingBucketName)?,
            credentials: cred_store.to_owned(),
            region,
        },
    };

    Ok(Box::new(backend))
}
