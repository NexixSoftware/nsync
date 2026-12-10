use serde::{Deserialize, Serialize};
pub mod r2;

#[derive(Serialize, Deserialize)]
pub enum Vendors {
    R2,
}
