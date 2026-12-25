//! Helpers of the tests. All names and numbers are invented.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use landsurvey_data::{Access, Actor, Body, Draft, NewAction, Program, Project};
use serde_json::{Value, json};

/// A folder of one test, below the build folder, removed at the end.
pub struct Folder(pub PathBuf);

impl Folder {
    /// Tests run side by side in one process, so each call gets a folder of its own.
    pub fn new(name: &str) -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let path =
            Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}-{count}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn person() -> Actor {
    Actor::Person { name: "A. Example".into(), licence: Some("LS 0000".into()) }
}

pub fn agent() -> Actor {
    Actor::Agent { name: "helper".into(), model: None, version: None, acts_for: "A. Example".into() }
}

pub fn action(command: &str) -> NewAction {
    NewAction {
        command: command.into(),
        request: body(json!({"project": "Lot-7"})),
        program: Program { name: "landsurvey".into(), version: "0.1.0".into(), build: None },
        actor: person(),
        time: "2026-12-25T08:00:00Z".into(),
        reason: None,
        inputs: Vec::new(),
        expected_action: None,
    }
}

pub fn because(command: &str, reason: &str) -> NewAction {
    NewAction { reason: Some(reason.into()), ..action(command) }
}

#[allow(clippy::needless_pass_by_value)]
pub fn body(value: Value) -> Body {
    Body::from_value(&value).unwrap()
}

/// The tests of the store use bodies as short as they can be, so nothing checks their fields.
pub fn draft(value: Value) -> Draft {
    Draft::unchecked(body(value))
}

pub fn project_body() -> Value {
    json!({"name": "Lot 7", "state": "California", "frame": "NAD83(2011) / California zone 5", "epoch": 2010.0})
}

pub fn create(folder: &Path) -> Project {
    Project::create(folder, &action("project create"), draft(project_body())).unwrap().0
}

pub fn open(folder: &Path) -> Project {
    Project::open(folder, Access::Write).unwrap()
}

/// Numbers that look random and are the same in each run (xorshift64*).
pub struct Numbers(pub u64);

impl Numbers {
    pub fn below(&mut self, limit: u64) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 16) % limit
    }
}

/// All bytes below a folder, by file, without the log and the shared memory of the database.
pub fn all_bytes(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut open = vec![folder.to_owned()];
    while let Some(folder) = open.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                open.push(path);
            } else if !path.to_string_lossy().ends_with("-shm") && !path.to_string_lossy().ends_with("-wal") {
                found.push((path.clone(), std::fs::read(path).unwrap()));
            }
        }
    }
    found.sort();
    found
}
