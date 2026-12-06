// nsync
// Copyright (C) 2026 NexixSoftware

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.

// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <http://www.gnu.org/licenses/>.

// src/main.rs

#![forbid(unsafe_code)]

mod cli;
mod config;
mod errors;
mod storage;

use crate::{
    cli::lib,
    config::{
        config::{self as cfg, create_default_config, get_config_path},
        credentials::create_default_cred_store,
    },
    r2::R2Controller,
    storage::{
        backend::StorageBackend,
        vendor::{Vendors, r2},
    },
};

// TODO: change this to be compile-time injected
pub const SEM_VER: &str = env!("CARGO_PKG_VERSION");

fn init() {
    let creds = create_default_cred_store();
    let conf = create_default_config(creds);
    let _ = cfg::create_config_file_if_not_exists(conf).expect("failed to find config path");
}

// TODO: create watch implementation
// TODO: begin StorageBackend implementation for R2/S3
// TODO: pipe in StorageBackend implementation
#[tokio::main]
async fn main() {
    let matches = lib::cli().get_matches();

    if matches.contains_id("init") {
        init();
        return;
    }

    let conf = cfg::parse_config(get_config_path()).expect("failed to parse config");
    let cred_store = conf.credentials();

    let backend = match conf.preferred_provider() {
        Vendors::R2 => R2Controller::new(
            cred_store.r2_account_id.clone().unwrap(),
            cred_store.r2_bucket_id.clone().unwrap(),
            cred_store.to_owned(),
        ),
    };

    match matches.subcommand() {
        Some(("sync", sync_matches)) => {
            if sync_matches.contains_id("file") {
                todo!("StorageBackend function to sync a single file to the upstream provider")
            } else if sync_matches.contains_id("directory") {
                if sync_matches.get_flag("recursive") {
                    todo!(
                        "StorageBackend function to sync an entire directory and all of it's subdirectories to the upstream provider"
                    )
                }

                todo!(
                    "StorageBackend function to sync an entire directory to the upstream provider"
                )
            }

            unreachable!()
        }
        Some(("watch", _)) => {
            unimplemented!("for v0.5");
        }
        _ => unreachable!(),
    }
}
