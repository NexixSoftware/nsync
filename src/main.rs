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

use std::path::Path;

use crate::{
    cli::lib,
    config::{
        config::{self as cfg, Config, get_config_path},
        credentials::create_default_cred_store,
    },
    storage::{
        backend::build_backend,
        vendor::{Vendors, r2::R2Controller},
    },
};

// TODO: change this to be compile-time injected
pub const SEM_VER: &str = env!("CARGO_PKG_VERSION");

fn init() {
    let creds = create_default_cred_store();
    let conf = Config::new(creds);
    let _ = cfg::create_config_file_if_not_exists(conf).expect("failed to write config");
}

// TODO: create watch implementation
// TODO: replace all .expect() or .unwrap() calls with error matching
// TODO: begin StorageBackend implementation for R2/S3
// TODO: pipe in StorageBackend implementation
#[tokio::main]
async fn main() {
    println!("main()");

    let matches = lib::cli().get_matches();

    if matches.get_flag("init") {
        init();
        return;
    }

    let conf = cfg::parse_config().expect("failed to parse config");
    let backend = build_backend(conf).expect("failed to build storage backend");

    match matches.subcommand() {
        Some(("sync", sync_matches)) => {
            let files: Vec<String> = sync_matches
                .clone()
                .remove_many("file")
                .map(|vals| vals.collect())
                .unwrap_or_default();

            let dirs: Vec<String> = sync_matches
                .clone()
                .remove_many("directory")
                .map(|vals| vals.collect())
                .unwrap_or_default();

            if !files.is_empty() {
                for file in files {
                    let path = Path::new(&file);
                    if backend.classifier(path).expect("failed to classify file") {
                        backend.upload(path).await.expect("failed to upload file");
                    } else {
                        backend.put(path).await.expect("failed to put file");
                    }
                }
            }

            if !dirs.is_empty() {
                for dir in dirs {
                    let path = Path::new(&dir);
                    if backend.classifier(path).expect("failed to classify file") {
                        backend.upload(path).await.expect("failed to upload file");
                    } else {
                        backend.put(path).await.expect("failed to put file");
                    }
                }
            }

            unreachable!()
        }
        Some(("watch", _)) => {
            unimplemented!("for v0.5");
        }
        _ => unreachable!(),
    }
}
