//! The number of the connector changes whenever the files it is built from change
//! (`docs/11-conector.md`, "The version of the connector").
//!
//! The hub tells which connector a Hermes runs by the SHA-256 of the file. A connector whose
//! sources changed but whose number did not leaves every Hermes installed before the update with
//! a file the hub no longer serves under the same number, and the panel cannot say "older". This
//! test reads `source-versions.txt`: one line per version, oldest first, each with the SHA-256 of
//! the sources of that version. It fails when the sources no longer match the last line, and says
//! whether the number must be raised or only the line written.

#![allow(clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// The file that records each version and the digest of its sources.
const RECORD: &str = "crates/arauto-connector/source-versions.txt";

/// The folders whose files build the connector: its own sources and those of the crates of this
/// workspace it depends on.
const FOLDERS: [&str; 3] = [
    "crates/arauto-connector/src",
    "crates/arauto-protocol/src",
    "crates/arauto-platform/src",
];

/// The single files that change what is built: the manifests, the versions of every
/// dependency, and the image that builds the files the hub serves.
const FILES: [&str; 6] = [
    "Cargo.toml",
    "Cargo.lock",
    "crates/arauto-connector/Cargo.toml",
    "crates/arauto-protocol/Cargo.toml",
    "crates/arauto-platform/Cargo.toml",
    "deploy/docker/Dockerfile",
];

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the folder of the workspace")
}

fn walk(root: &Path, folder: &Path, out: &mut Vec<String>) {
    for entry in fs::read_dir(folder).expect("a folder of the sources") {
        let entry = entry.expect("an entry of a folder");
        let kind = entry.file_type().expect("the kind of an entry");
        let path = entry.path();
        if kind.is_symlink() {
            // A link could lead outside the workspace or loop; the sources hold none.
            panic!(
                "{} is a link; the sources of the connector hold none",
                path.display()
            );
        } else if kind.is_dir() {
            walk(root, &path, out);
        } else {
            let relative = path
                .strip_prefix(root)
                .expect("a path inside the workspace");
            out.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// The SHA-256 of the sources: each file by its path from the root of the workspace, in order,
/// with its line endings read as `\n` so that a Windows checkout gives the same digest.
fn digest_of_sources(root: &Path) -> String {
    let mut paths: Vec<String> = FILES.iter().map(|file| (*file).to_owned()).collect();
    for folder in FOLDERS {
        walk(root, &root.join(folder), &mut paths);
    }
    paths.sort();
    let mut hasher = Sha256::new();
    for path in &paths {
        let content = fs::read(root.join(path)).expect("a file of the sources");
        let content: Vec<u8> = content.into_iter().filter(|byte| *byte != b'\r').collect();
        hasher.update(path.as_bytes());
        hasher.update([0]);
        hasher.update((content.len() as u64).to_le_bytes());
        hasher.update(&content);
    }
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The lines of the record that are not comments: `(version, digest)`, oldest first.
fn recorded(root: &Path) -> Vec<(String, String)> {
    fs::read_to_string(root.join(RECORD))
        .expect("the record of the versions of the connector")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (version, digest) = line
                .split_once(' ')
                .unwrap_or_else(|| panic!("a line of {RECORD} is `VERSION DIGEST`: {line}"));
            (version.to_owned(), digest.trim().to_owned())
        })
        .collect()
}

fn numbers(version: &str) -> (u32, u32, u32) {
    let parts: Vec<u32> = version
        .split('.')
        .map(|part| part.parse().expect("a version of three numbers"))
        .collect();
    match parts.as_slice() {
        [major, minor, patch] => (*major, *minor, *patch),
        _ => panic!("a version of three numbers: {version}"),
    }
}

#[test]
fn the_number_of_the_connector_changes_with_its_sources() {
    let root = workspace();
    let current = digest_of_sources(&root);
    let version = env!("CARGO_PKG_VERSION");
    let lines = recorded(&root);
    let (last_version, last_digest) = lines.last().expect("at least one version in the record");
    for pair in lines.windows(2) {
        assert!(
            numbers(&pair[0].0) < numbers(&pair[1].0),
            "the versions of {RECORD} go up, one line each: {} then {}",
            pair[0].0,
            pair[1].0
        );
    }
    if *last_digest == current && last_version == version {
        return;
    }
    if last_version == version {
        panic!(
            "The sources of the connector changed, but its version is still {version}. Raise the \
             version in crates/arauto-connector/Cargo.toml and in its entry of Cargo.lock, run \
             this test again and add the line it prints to {RECORD}. A Hermes installed before \
             would otherwise run a file the hub no longer serves under the same number. Only when \
             {version} was never pushed: replace its last line with\n{version} {current}"
        );
    }
    panic!(
        "The version of the connector is {version} and {RECORD} ends at {last_version}. Add this \
         line at the end of {RECORD}:\n{version} {current}"
    );
}
