// src/storage/vendor/r2.rs
use async_trait::async_trait;
use mime_guess;
use s3::{self, Bucket, Region};
use std::{fs::File as StdFile, path::Path, sync::Arc};
use tokio::{
    fs::File,
    io::{AsyncReadExt, BufReader},
};

use crate::{
    config::credentials::CredentialStore,
    errors::{
        creds::CredError,
        storage::{
            HttpErrorCodes,
            StorageError::{self, HttpError},
        },
    },
    storage::{backend::StorageBackend, guard},
};

pub struct R2Controller {
    pub account_id: String,
    pub bucket_name: String,
    pub credentials: CredentialStore,
}

const PART_SIZE: usize = 6 * 1024 * 1024; // 6 MiB

#[async_trait]
impl StorageBackend for R2Controller {
    fn classifier(&self, file_path: &Path) -> Result<bool, StorageError> {
        let file_metadata = StdFile::open(file_path)?.metadata()?;

        if file_metadata.len() >= PART_SIZE as u64 {
            return Ok(true);
        }

        Ok(false)
    }

    // TODO: pipe in encryption logic when Cipher is complete
    // upload will upload a file thats >6mib
    async fn upload(&self, file_path: &Path) -> Result<Option<[u8; 32]>, StorageError> {
        let region = Region::R2Eu {
            account_id: self.account_id.clone(),
        };

        let creds = self
            .credentials
            .s3_credentials
            .clone()
            .ok_or(CredError::MissingCredentials)?;

        let bucket =
            Arc::new(Bucket::new(&self.bucket_name.clone(), region, creds)?.with_path_style());

        let file_type = mime_guess::from_path(file_path).first_or_octet_stream();
        let file_name = file_path
            .file_name()
            .ok_or(StorageError::InvalidPath(format!("{:?}", file_path)))?
            .to_str()
            .ok_or(StorageError::InvalidPath(
                "failed to decode path as utf8".to_string(),
            ))?; // TODO: replace with utf8 error

        let mut file = BufReader::new(File::open(file_path).await?);

        let upload = bucket
            .initiate_multipart_upload(file_name, &file_type.to_string())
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
                .put_multipart_chunk(
                    buf,
                    file_name,
                    part_number,
                    &upload.upload_id,
                    &file_type.to_string(),
                )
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

        println!("DONE!");

        Ok(Some(blake3.finalize().as_bytes().clone()))
    }

    // Small file uploads <5mib
    async fn put(&self, file_path: &Path) -> Result<[u8; 32], StorageError> {
        let region = Region::R2Eu {
            account_id: self.account_id.clone(),
        };

        let creds = self
            .credentials
            .s3_credentials
            .clone()
            .ok_or(CredError::MissingCredentials)?;

        let bucket =
            Arc::new(Bucket::new(&self.bucket_name.clone(), region, creds)?.with_path_style());

        let file_type = mime_guess::from_path(file_path).first_or_octet_stream();
        let file_name = file_path
            .file_name()
            .ok_or(StorageError::InvalidPath(format!("{:?}", file_path)))?
            .to_str()
            .ok_or(StorageError::InvalidPath(
                "failed to decode path as utf8".to_string(),
            ))?; // TODO: replace with utf8 error

        let mut file = BufReader::new(File::open(file_path).await?);

        let mut blake3 = blake3::Hasher::new();

        let mut buf = vec![0u8; PART_SIZE];

        let n = file.read_exact(&mut buf).await?;
        buf.truncate(n);

        blake3.update(&buf);

        let path = file_path.to_str().ok_or(StorageError::InvalidPath(
            "failed to decode path as utf8".to_string(),
        ))?;
        let resp = bucket.put_object(path, &buf).await?;

        let hash = blake3.finalize().as_bytes().to_owned();

        return match resp.status_code() {
            400 => return Err(HttpError(HttpErrorCodes::C400)),
            401 => return Err(HttpError(HttpErrorCodes::C401)),
            402 => return Err(HttpError(HttpErrorCodes::C402)),
            403 => return Err(HttpError(HttpErrorCodes::C403)),
            404 => return Err(HttpError(HttpErrorCodes::C404)),
            405 => return Err(HttpError(HttpErrorCodes::C405)),
            406 => return Err(HttpError(HttpErrorCodes::C406)),
            407 => return Err(HttpError(HttpErrorCodes::C407)),
            408 => return Err(HttpError(HttpErrorCodes::C408)),
            415 => return Err(HttpError(HttpErrorCodes::C415)),
            451 => return Err(HttpError(HttpErrorCodes::C451)),
            500 => return Err(HttpError(HttpErrorCodes::C500)),
            501 => return Err(HttpError(HttpErrorCodes::C501)),
            502 => return Err(HttpError(HttpErrorCodes::C502)),
            503 => return Err(HttpError(HttpErrorCodes::C503)),
            504 => return Err(HttpError(HttpErrorCodes::C504)),
            507 => return Err(HttpError(HttpErrorCodes::C507)),
            200..=299 => Ok(hash), // success path
            status => Err(HttpError(HttpErrorCodes::Other(status))), // everything else
        };
    }

    //
    async fn put_manifest(&self, m: serde_json::Value) -> Result<(), StorageError> {
        todo!()
    }

    async fn delete(&self) -> Result<(), StorageError> {
        todo!()
    }

    async fn query(&self) -> Result<(), StorageError> {
        todo!()
    }

    async fn list(&self) -> Result<(), StorageError> {
        todo!()
    }
}
