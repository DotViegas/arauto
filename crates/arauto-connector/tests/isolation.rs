//! No test of the connector reaches a Hermes installed on the machine.
//!
//! The connector looks for `hermes` in the `PATH` and in fixed places of the user, and `leave`,
//! `join` and `register` change the Hermes they find. On a machine that has one, a test that
//! starts the program without hiding it removes or replaces the entry of the real connector.
//!
//! The proof uses decoys: programs named `hermes` that record each call, in every place of the
//! environment where the connector looks. This test program starts itself again with an
//! environment that leads to them, and there it runs the helpers the other tests use. No decoy
//! may be called. The first test shows that the same decoys are called without the isolation.
//!
//! What no decoy covers: the fixed places of Unix outside the folder of the user (`/opt/hermes`).
//! Only the name in `ARAUTO_HERMES_BIN` hides them. On a machine that has them, the parts that
//! take that name away do not run.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/mod.rs"]
mod common;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use arauto_testkit::hermes::{FakeHermes, built_example, registry};
use tokio::process::Command;

use crate::common::{Folder, PROGRAM, command, eventually, ran};

/// Set only on the copy of this test program: which helper it runs.
const CHILD: &str = "ARAUTO_ISOLATION_TEST_CHILD";

/// The variables of the folder of the user, on every system.
const USER_VARIABLES: [&str; 4] = ["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"];

/// The command that did the damage: with no device and no hub it goes straight to
/// `hermes mcp remove arauto`.
const LEAVE: [&str; 2] = ["leave", "--local"];

/// The exit code of a `leave` that could not remove the entry.
const NOT_UNREGISTERED: i32 = 10;

/// The programs named `hermes` that nothing may call.
struct Decoys {
    /// In the `PATH`, and in `ARAUTO_HERMES_BIN`.
    path: FakeHermes,
    /// The folder of the user, with a decoy in each place the connector tries inside it.
    user: tempfile::TempDir,
}

impl Decoys {
    fn new() -> Self {
        let decoys = Self {
            path: FakeHermes::new(&built_example("fake_hermes")),
            user: tempfile::tempdir().unwrap(),
        };
        for folder in decoys.user_places() {
            std::fs::create_dir_all(&folder).unwrap();
            let program = folder.join(format!("hermes{}", std::env::consts::EXE_SUFFIX));
            std::fs::copy(decoys.path.program(), program).unwrap();
        }
        decoys
    }

    /// `LOCALAPPDATA` on Windows and `HOME` on Unix.
    fn user_places(&self) -> [PathBuf; 2] {
        let user = self.user.path();
        [
            user.join("hermes").join("bin"),
            user.join(".local").join("bin"),
        ]
    }

    /// The calls the decoys received.
    fn calls(&self) -> Vec<String> {
        let mut folders = vec![self.path.folder().to_path_buf()];
        folders.extend(self.user_places());
        folders
            .iter()
            .filter_map(|folder| std::fs::read_to_string(folder.join(registry::CALLS_FILE)).ok())
            .flat_map(|text| text.lines().map(str::to_owned).collect::<Vec<_>>())
            .collect()
    }
}

/// Whether this machine has no Hermes in the places that no variable hides.
fn no_fixed_hermes() -> bool {
    let free = cfg!(not(unix)) || !Path::new("/opt/hermes").exists();
    if !free {
        eprintln!("this machine has /opt/hermes: a part of this test did not run");
    }
    free
}

/// A folder of a connector that exists and is empty.
fn empty_folder() -> Folder {
    let folder = Folder::new();
    std::fs::create_dir(&folder.home).unwrap();
    folder
}

/// The decoys work: without the isolation the connector calls the one of the `PATH`, and the one
/// of the user when the `PATH` has none. Nothing here leads to a real Hermes.
#[tokio::test]
async fn without_the_isolation_the_decoys_are_called() {
    if !no_fixed_hermes() {
        return;
    }
    for in_path in [true, false] {
        let decoys = Decoys::new();
        let folder = empty_folder();
        let nowhere = folder.home.with_file_name("nowhere");
        let (path, user) = if in_path {
            (decoys.path.folder(), nowhere.as_path())
        } else {
            (nowhere.as_path(), decoys.user.path())
        };
        let mut command = Command::new(PROGRAM);
        command
            .args(LEAVE)
            .arg("--home")
            .arg(&folder.home)
            .env_remove("ARAUTO_HERMES_BIN")
            .env("PATH", path)
            .envs(USER_VARIABLES.map(|name| (name, user)))
            .stdin(Stdio::null());
        let ran = ran(command).await;
        assert_eq!(ran.code, Some(NOT_UNREGISTERED), "{ran:?}");
        assert_eq!(
            decoys.calls(),
            [r#"["mcp","remove","arauto"]"#],
            "in the PATH: {in_path}"
        );
    }
}

/// With the decoys in everything the tests inherit, the helpers of the tests call none of them.
#[tokio::test]
async fn the_helpers_of_the_tests_never_run_an_inherited_hermes() {
    if let Ok(helper) = std::env::var(CHILD) {
        return play(&helper).await;
    }
    for helper in ["command", "command without the name", "copy"] {
        if helper == "command without the name" && !no_fixed_hermes() {
            continue;
        }
        let decoys = Decoys::new();
        let mut child = Command::new(std::env::current_exe().unwrap());
        child
            .args([
                "--exact",
                "the_helpers_of_the_tests_never_run_an_inherited_hermes",
            ])
            .env(CHILD, helper)
            .env("ARAUTO_HERMES_BIN", decoys.path.program())
            .env("PATH", decoys.path.folder())
            .envs(USER_VARIABLES.map(|name| (name, decoys.user.path())))
            .stdin(Stdio::null())
            .kill_on_drop(true);
        let ran = ran(child).await;
        let calls = decoys.calls();
        assert!(calls.is_empty(), "{helper}: a decoy was called: {calls:?}");
        assert_eq!(ran.code, Some(0), "{helper}: {ran:?}");
        assert!(ran.stdout.contains("1 passed"), "{helper}: {ran:?}");
    }
}

/// What the copy of this test program does, where every Hermes it inherits is a decoy.
async fn play(helper: &str) {
    let folder = empty_folder();
    match helper {
        // As `run` and `Copy::start` start it.
        "command" => {
            let command = command(&folder.home, &LEAVE);
            // The name is what hides `/opt/hermes`, where no decoy can be.
            let named = command.as_std().get_envs().any(|(name, value)| {
                name == "ARAUTO_HERMES_BIN"
                    && value.is_some_and(|program| {
                        let program = Path::new(program);
                        program.is_absolute() && !program.exists()
                    })
            });
            assert!(named, "no program that is not there is named: {command:?}");
            let ran = ran(command).await;
            assert_eq!(ran.code, Some(NOT_UNREGISTERED), "{ran:?}");
        }
        // The second layer alone: the `PATH` and the folders of the user.
        "command without the name" => {
            let mut command = command(&folder.home, &LEAVE);
            command.env_remove("ARAUTO_HERMES_BIN");
            let ran = ran(command).await;
            assert_eq!(ran.code, Some(NOT_UNREGISTERED), "{ran:?}");
        }
        // As a fake Hermes starts it: the only Hermes it finds is that one.
        "copy" => {
            let hermes = FakeHermes::new(&built_example("fake_hermes"));
            let mut arguments: Vec<OsString> = LEAVE.map(OsString::from).to_vec();
            arguments.extend(["--home".into(), folder.home.clone().into()]);
            let mut copy = hermes.start_command(Path::new(PROGRAM), &arguments);
            eventually("the command ends", Duration::from_secs(60), || {
                let ended = copy.exited().is_some();
                async move { ended }
            })
            .await;
            assert_eq!(hermes.calls(), [["mcp", "remove", "arauto"]]);
        }
        other => panic!("not a helper: {other}"),
    }
}

/// The program is started only through the helpers above. This is a **source check**: a test
/// that starts it by itself inherits the environment of the machine, and this one fails until it
/// uses `common::command` or a fake Hermes.
#[test]
fn only_the_helpers_start_the_program() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut pending = vec![tests.clone()];
    let mut found = Vec::new();
    let mut read = 0;
    while let Some(folder) = pending.pop() {
        for entry in std::fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let name = path.strip_prefix(&tests).unwrap().to_string_lossy();
            let name = name.replace('\\', "/");
            if ["common/mod.rs", "isolation.rs"].contains(&name.as_str()) {
                continue;
            }
            read += 1;
            let text = std::fs::read_to_string(&path).unwrap();
            for (number, line) in text.lines().enumerate() {
                let starts = line.contains("Command::new(") && line.contains("PROGRAM");
                if starts || line.contains("CARGO_BIN_EXE") {
                    found.push(format!("{name}:{}: {}", number + 1, line.trim()));
                }
            }
        }
    }
    assert!(read > 10, "the tests were not found");
    assert!(
        found.is_empty(),
        "started without the isolation:\n{}",
        found.join("\n")
    );
}
