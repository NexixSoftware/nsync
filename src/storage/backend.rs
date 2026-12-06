use std::path::Path;

use crate::config::credentials::{AllowedCredentials, CredentialStore};
use crate::errors::storage::StorageError;

pub trait StorageBackend {
    fn new(account_id: String, bucket_name: String, credentials: CredentialStore) -> Self;

    async fn upload(&self, file_path: &Path) -> Result<Option<[u8; 32]>, StorageError>; // multipart

    async fn put(&self, file_path: &Path); // small files

    async fn put_manifest(&self, m: serde_json::Value); // manifest files

    async fn delete();

    async fn query();

    async fn list();
}
