use dotenvy::dotenv;
use s3::creds::{Credentials, error::CredentialsError};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub enum AllowedCredentials {
    Env,
    OsSecureEnclave,
    Tpm,
    File,
}

pub fn load_credentials(creds: &AllowedCredentials) -> Result<Credentials, CredentialsError> {
    match creds {
        AllowedCredentials::Env => {
            let _ = dotenv();
            Credentials::from_env()
        }
        AllowedCredentials::OsSecureEnclave => todo!(),
        AllowedCredentials::Tpm => todo!(),
        AllowedCredentials::File => todo!(),
    }
}
