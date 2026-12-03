use dotenvy::dotenv;
use s3::creds::{Credentials, error::CredentialsError};
use serde::{Deserialize, Serialize};

use crate::errors::creds::CredError;

#[derive(Serialize, Deserialize)]
pub enum AllowedCredentials {
    Env,
    OsSecureEnclave,
    Tpm,
    File,
}

#[derive(Serialize, Deserialize)]
pub struct CredentialStore {
    pub s3_credentials: Credentials,
    pub r2_account_id: Option<String>,
    pub r2_bucket_id: Option<String>,
}

impl CredentialStore {
    pub fn new(c: AllowedCredentials) -> Self {
        Self {
            s3_credentials: load_credentials(&c).expect("failed to load creds"),
            r2_account_id: ,
            r2_bucket_id: (),
        }
    }
}

fn load_credentials(creds: &AllowedCredentials) -> Result<Credentials, CredError> {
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
