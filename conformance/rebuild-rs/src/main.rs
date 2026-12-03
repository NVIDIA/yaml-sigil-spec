// SPDX-FileCopyrightText: Copyright 2026 NVIDIA CORPORATION & AFFILIATES
// SPDX-License-Identifier: Apache-2.0

//! Rebuild every fixture in every conformance subdirectory.
//!
//! Write fixtures under `$CONFORMANCE_ROOT/v1alpha1/<suite>`. The root defaults
//! to `/work` for the container's volume mount. `CONFORMANCE_VERSION` defaults
//! to `v1alpha1` only when unset; no other version is supported.
//!
//! From `conformance/rebuild-rs/`, run locally with:
//!
//! ```text
//! CONFORMANCE_ROOT=$(realpath ..) cargo run --release --locked
//! ```

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use yamlsigil_pinned_dir::PinnedDir;

mod acvp;
mod alg_ecdsa;
mod alg_ed25519;
mod b64;
mod base64_gen;
mod key_id;
mod p256;
mod protobuf_conformance;
mod schema_alignment;
mod transcoding;
mod util;
mod verification_runtime;
mod wire;
mod yaml_decomposition;
mod yaml_signature_conformance;

type Generator = fn(&PinnedDir) -> std::io::Result<()>;

const SUBDIRS: &[(&str, Generator)] = &[
    ("yaml-decomposition", yaml_decomposition::generate),
    ("protobuf-conformance", protobuf_conformance::generate),
    (
        "yaml-signature-conformance",
        yaml_signature_conformance::generate,
    ),
    ("schema-alignment", schema_alignment::generate),
    ("transcoding", transcoding::generate),
    ("verification-runtime", verification_runtime::generate),
    ("key-id", key_id::generate),
    ("base64", base64_gen::generate),
    ("alg-ed25519", alg_ed25519::generate),
    ("alg-ecdsa", alg_ecdsa::generate),
];

fn main() -> ExitCode {
    // Validate selection before opening or creating any output directory.
    let version = match env::var("CONFORMANCE_VERSION") {
        Ok(value) if value == "v1alpha1" => value,
        Err(env::VarError::NotPresent) => "v1alpha1".to_string(),
        _ => {
            eprintln!("CONFORMANCE_VERSION must be v1alpha1 (or unset)");
            return ExitCode::FAILURE;
        }
    };
    let root_str = env::var("CONFORMANCE_ROOT").unwrap_or_else(|_| "/work".to_string());
    let root = match PathBuf::from(&root_str).canonicalize() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("work root does not exist: {root_str} ({e})");
            return ExitCode::FAILURE;
        }
    };
    let root_dir = match PinnedDir::open(&root) {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!("cannot pin work root {}: {e}", root.display());
            return ExitCode::FAILURE;
        }
    };
    let version_dir = match root_dir.ensure_child(&version) {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!("cannot pin version directory {version}: {e}");
            return ExitCode::FAILURE;
        }
    };
    for (name, generator) in SUBDIRS {
        let subdir = match version_dir.ensure_child(name) {
            Ok(dir) => dir,
            Err(e) => {
                eprintln!(
                    "cannot pin subdirectory {}: {e}",
                    root.join(&version).join(name).display()
                );
                return ExitCode::FAILURE;
            }
        };
        println!("=== {name} ===");
        if let Err(e) = generator(&subdir) {
            eprintln!("{name}: {e}");
            return ExitCode::FAILURE;
        }
    }
    println!("\ndone — rebuild complete.");
    ExitCode::SUCCESS
}
