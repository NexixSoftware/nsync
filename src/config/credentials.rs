use dotenvy::dotenv;
use s3::creds::{Credentials, error::CredentialsError};
use serde::{Deserialize, Serialize};

use crate::{config::config::Config, errors::creds::CredError};

#[derive(Serialize, Deserialize, Clone)]
pub enum AllowedCredentials {
    Env,
    OsSecureEnclave,
    Tpm,
    File,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct CredentialStore {
    pub credential_storage: AllowedCredentials,
    pub s3_credentials: Option<Credentials>,
    pub s3_region: Option<String>,
    pub r2_account_id: Option<String>,
    pub r2_bucket_id: Option<String>,
}

impl CredentialStore {
    pub fn new(c: Config) -> Result<Self, CredError> {
        let cred_storage = &c.credentials().credential_storage;

        Ok(Self {
            credential_storage: cred_storage.to_owned(),
            s3_credentials: Some(load_credentials(cred_storage)?),
            s3_region: None,
            r2_account_id: None,
            r2_bucket_id: None,
        })
    }
}

pub fn load_credentials(creds: &AllowedCredentials) -> Result<Credentials, CredError> {
    match creds {
        AllowedCredentials::Env => {
            let _ = dotenv();
            let creds = Credentials::from_env()?;
            Ok(creds)
        }
        AllowedCredentials::OsSecureEnclave => todo!(),
        AllowedCredentials::Tpm => todo!(),
        AllowedCredentials::File => todo!(),
    }
}

pub fn create_default_cred_store() -> CredentialStore {
    CredentialStore {
        credential_storage: AllowedCredentials::Env,
        s3_credentials: None,
        s3_region: None,
        r2_account_id: None,
        r2_bucket_id: None,
    }
}
