// src/storage/guard.rs

use std::sync::Arc;

pub struct MultipartGuard {
    bucket: Arc<Box<s3::Bucket>>, // clone-able; rust-s3's Bucket is Arc-backed internally
    key: String,                  // the file_name you upload under
    upload_id: String,
    armed: bool, // false once complete succeeds
}

impl MultipartGuard {
    pub fn arm(bucket: Arc<Box<s3::Bucket>>, key: &str, upload_id: &str) -> Self {
        Self {
            bucket,
            key: key.to_string(),
            upload_id: upload_id.to_string(),
            armed: true,
        }
    }

    pub fn disarm(mut self) {
        self.armed = false;
    }
}

impl Drop for MultipartGuard {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }

        let backend = self.bucket.clone();
        let key = self.key.clone();
        let id = self.upload_id.clone();

        tokio::spawn(async move {
            let _ = backend.abort_upload(&key, &id).await; // best-effort
        });
    }
}
