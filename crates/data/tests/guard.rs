//! What the crate must not do (DATA-LAYER.md, 3.3 and 6).
#![allow(clippy::unwrap_used)]

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

fn sources() -> Vec<(String, String)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| {
            assert!(path.is_file(), "this test does not look into folders below src");
            (path.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(path).unwrap())
        })
        .collect();
    found.sort();
    found
}

/// Files whose code, without comments, holds a text.
fn users_of(text: &str) -> Vec<String> {
    let code = |source: &str| {
        source.lines().map(|line| line.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n")
    };
    sources().into_iter().filter(|(_, source)| code(source).contains(text)).map(|(name, _)| name).collect()
}

#[test]
fn the_code_names_no_network_clock_or_screen() {
    for text in [
        "std::net",
        "net::",
        "TcpStream",
        "UdpSocket",
        "SystemTime",
        "println!",
        "eprint",
        "std::process::Command",
    ] {
        assert!(users_of(text).is_empty(), "{text}: {:?}", users_of(text));
    }
}

#[test]
fn each_library_is_called_in_one_module() {
    assert_eq!(users_of("rusqlite::"), ["sqlite.rs"]);
    assert_eq!(users_of("sha2::"), ["hash.rs"]);
}

#[test]
fn sqlite_is_the_one_that_was_chosen() {
    assert_eq!(rusqlite::version(), landsurvey_data::SQLITE_VERSION);
}

/// Every package that the crate can bring along, for any system, and those for building it. None of
/// them opens connections. A new one has to be looked at and added here.
#[test]
fn the_tree_has_no_network_crate() {
    let known: BTreeSet<&str> = [
        "bitflags",
        "block-buffer",
        "cc",
        "cfg-if",
        "cpufeatures",
        "crypto-common",
        "digest",
        "fallible-iterator",
        "fallible-streaming-iterator",
        "find-msvc-tools",
        "hybrid-array",
        "itoa",
        "landsurvey-core",
        "landsurvey-data",
        "landsurvey-testkit",
        "libc",
        "libsqlite3-sys",
        "memchr",
        "pkg-config",
        "proc-macro2",
        "quote",
        "rusqlite",
        "serde",
        "serde_core",
        "serde_derive",
        "serde_json",
        "sha2",
        "shlex",
        "smallvec",
        "syn",
        "typenum",
        "unicode-ident",
        "vcpkg",
        "zmij",
    ]
    .into();
    let lock =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock")).unwrap();
    let mut needs: HashMap<String, Vec<String>> = HashMap::new();
    for package in lock.replace("\r\n", "\n").split("[[package]]").skip(1) {
        let quoted = |line: &str| line.split('"').nth(1).unwrap_or_default().to_owned();
        let name = quoted(package.lines().find(|line| line.starts_with("name = ")).unwrap());
        let list = package.lines().filter(|line| line.starts_with(" \""));
        let list = list.map(|line| quoted(line).split(' ').next().unwrap().to_owned());
        needs.entry(name).or_default().extend(list);
    }
    let mut tree = BTreeSet::new();
    let mut open = vec!["landsurvey-data".to_owned()];
    while let Some(name) = open.pop() {
        if tree.insert(name.clone()) {
            open.extend(needs[&name].iter().cloned());
        }
    }
    let new: Vec<_> = tree.iter().filter(|name| !known.contains(name.as_str())).collect();
    assert!(new.is_empty(), "not looked at yet: {new:?}");
    assert!(tree.contains("rusqlite"));
}
