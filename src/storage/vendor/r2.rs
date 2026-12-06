// src/storage/vendor/r2.rs
use s3::{self, Bucket, Region};
use std::{path::Path, sync::Arc};
use tokio::{
    fs::{self, File},
    io::{AsyncReadExt, BufReader},
};

use crate::{
    config::credentials::{AllowedCredentials, CredentialStore, load_credentials},
    errors::storage::StorageError,
    storage::{backend::StorageBackend, guard},
};

pub struct R2Controller {
    account_id: String,
    bucket_name: String,
    credentials: CredentialStore,
}

const PART_SIZE: usize = 6 * 1024 * 1024; // 6 MiB

impl StorageBackend for R2Controller {
    fn new(account_id: String, bucket_name: String, credentials: CredentialStore) -> Self {
        Self {
            account_id,
            bucket_name,
            credentials,
        }
    }

    // TODO: pipe in encryption logic when Cipher is complete
    // upload will upload a file thats >6mib
    async fn upload(&self, file_path: &Path) -> Result<Option<[u8; 32]>, StorageError> {
        let file_metadata = fs::metadata(file_path).await?;
        if file_metadata.len() < PART_SIZE as u64 {
            return Ok(None);
        }

        let region = Region::R2Eu {
            account_id: self.account_id.clone(),
        };

        let creds = self
            .credentials
            .s3_credentials
            .clone()
            .expect("no valid s3 credentials");

        let bucket =
            Arc::new(Bucket::new(&self.bucket_name.clone(), region, creds)?.with_path_style());

        let file_type = file_metadata.file_type();
        let file_type = format!("{:?}", file_type);
        let file_name = file_path
            .file_name()
            .ok_or(StorageError::InvalidPath(format!("{:?}", file_path)))?
            .to_str()
            .ok_or(StorageError::InvalidPath(
                "failed to decode path as utf8".to_string(),
            ))?; // TODO: replace with utf8 error

        let mut file = BufReader::new(File::open(file_path).await?);

        let upload = bucket
            .initiate_multipart_upload(file_name, &file_type)
            .await?;

        let r2_guard = guard::MultipartGuard::arm(bucket.clone(), file_name, &upload.upload_id);

        let mut blake3 = blake3::Hasher::new();

        let mut parts = vec![];
        let mut part_number: u32 = 1;
        let mut running_total = 0;

        loop {
            let mut buf = vec![0u8; PART_SIZE];
            while running_total < PART_SIZE {
                let n = file.read(&mut buf[running_total..]).await?;

                if n == 0 {
                    break; // EOF
                }

                running_total += n;
            }

            if running_total == 0 {
                break; // EOF
            }
            buf.truncate(running_total);

            // update hash with buffer content
            blake3.update(&buf);

            match bucket
                .put_multipart_chunk(buf, file_name, part_number, &upload.upload_id, &file_type)
                .await
            {
                Ok(part) => parts.push(part),
                Err(e) => {
                    bucket.abort_upload(file_name, &upload.upload_id).await?;
                    return Err(StorageError::S3(e));
                }
            };

            part_number += 1;
            running_total = 0;
        }

        bucket
            .complete_multipart_upload(file_name, &upload.upload_id, parts)
            .await?;

        r2_guard.disarm();

        Ok(Some(blake3.finalize().as_bytes().clone()))
    }

    // Small file uploads <5mib
    async fn put(&self, file_path: &Path) {
        todo!()
    }

    //
    async fn put_manifest(&self, m: serde_json::Value) {
        todo!()
    }

    async fn delete() {
        todo!()
    }

    async fn query() {
        todo!()
    }

    async fn list() {
        todo!()
    }
}
