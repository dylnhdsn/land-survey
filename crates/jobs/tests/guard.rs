//! What the crate must not do, and that no error name is missing from the lists.
#![allow(clippy::unwrap_used)]

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use landsurvey_jobs::table::{COMMANDS, NOT_GIVEN};

fn file(name: &str) -> String {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(name);
    std::fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

#[test]
fn the_code_names_no_network_clock_or_screen() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        assert!(path.is_file(), "this test does not look into folders below src");
        let text = std::fs::read_to_string(&path).unwrap();
        for (number, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap();
            for word in
                ["net::", "TcpStream", "UdpSocket", "SystemTime", "println!", "eprint", "process::Command"]
            {
                assert!(!code.contains(word), "{}:{}: {word}", path.display(), number + 1);
            }
        }
    }
}

const KNOWN: &str = "adler2 autocfg bytemuck bytemuck_derive byteorder bzip2-rs crc32fast crunchy defer \
dyn-stack dyn-stack-macros enum-as-inner equator equator-macro faer faer-traits flate2 gemm gemm-c32 gemm-c64 \
gemm-common gemm-f16 gemm-f32 gemm-f64 generativity half heck hermit-abi interpol libm miniz_oxide nano-gemm \
nano-gemm-c32 nano-gemm-c64 nano-gemm-codegen nano-gemm-core nano-gemm-f32 nano-gemm-f64 num-complex num-traits \
num_cpus once_cell paste private-gemm-x86 pulp pulp-wasm-simd-flag qd raw-cpuid reborrow same-file seq-macro \
simd-adler32 sysctl thiserror thiserror-impl tinyvec version_check walkdir winapi-util windows-link windows-sys \
zerocopy zerocopy-derive";

/// All packages behind one.
fn tree(root: &str) -> BTreeSet<String> {
    let mut needs: HashMap<String, Vec<String>> = HashMap::new();
    for package in file("Cargo.lock").split("[[package]]").skip(1) {
        let quoted = |line: &str| line.split('"').nth(1).unwrap_or_default().to_owned();
        let name = quoted(package.lines().find(|line| line.starts_with("name = ")).unwrap());
        let list = package.lines().filter(|line| line.starts_with(" \""));
        let list = list.map(|line| quoted(line).split(' ').next().unwrap().to_owned());
        needs.entry(name).or_default().extend(list);
    }
    let (mut tree, mut open) = (BTreeSet::new(), vec![root.to_owned()]);
    while let Some(name) = open.pop() {
        if tree.insert(name.clone()) {
            open.extend(needs[&name].iter().cloned());
        }
    }
    tree
}

/// `landsurvey-data` tests its own packages one by one. On top come crates of this project, and what
/// they bring: `flate2` and `bzip2-rs` unpack files, `faer` solves the equations, and the rest is
/// behind these three. None of it opens connections (docs/dev/DEPENDENCIES.md). A new one has to be
/// looked at.
#[test]
fn only_known_packages_come_on_top_of_the_data_layer() {
    let data = tree("landsurvey-data");
    let own = tree("landsurvey-jobs");
    let known = KNOWN.split_whitespace().collect::<BTreeSet<_>>();
    let new: Vec<_> = own
        .difference(&data)
        .filter(|name| !name.starts_with("landsurvey-") && !known.contains(name.as_str()))
        .collect();
    assert!(new.is_empty(), "{new:?}");
}

/// The words that `fn name` of an error type gives.
fn names(path: &str) -> BTreeSet<String> {
    let text = file(path);
    let body = text.split("fn name(").nth(1).unwrap().split("\n    }\n").next().unwrap();
    let words: BTreeSet<String> = body.split('"').skip(1).step_by(2).map(str::to_owned).collect();
    assert!(!words.is_empty(), "{path}");
    words
}

#[test]
fn every_error_name_is_in_the_lists() {
    let own: BTreeSet<String> = ["crates/data/src/error.rs", "crates/jobs/src/error.rs"]
        .iter()
        .flat_map(|path| names(path))
        .collect();
    let given: BTreeSet<String> =
        COMMANDS.iter().flat_map(|entry| entry.error_names()).map(str::to_owned).collect();
    let not_given: BTreeSet<String> = NOT_GIVEN.iter().map(|(name, _)| (*name).to_owned()).collect();
    let listed: BTreeSet<String> = given.union(&not_given).cloned().collect();
    assert_eq!(own.difference(&listed).collect::<Vec<_>>(), Vec::<&String>::new(), "not in the table");
    assert_eq!(given.intersection(&not_given).collect::<Vec<_>>(), Vec::<&String>::new(), "in both lists");

    // Nothing in the table that no code gives.
    let mut known = own.clone();
    for library in ["core", "geodesy", "observations", "adjust", "cogo", "gnss"] {
        known.extend(names(&format!("crates/{library}/src/error.rs")));
    }
    known.extend(landsurvey_jobs::table::FORMATS.iter().map(|name| (*name).to_owned()));
    let request = file("crates/cli/src/request.rs");
    let invented: Vec<_> = given
        .iter()
        .filter(|name| !known.contains(*name) && !request.contains(&format!("\"{name}\"")))
        .collect();
    assert!(invented.is_empty(), "no code gives {invented:?}");

    let design = file("docs/dev/DATA-LAYER.md");
    let part = design.split("### 4.3").nth(1).unwrap().split("### 4.4").next().unwrap();
    let missing: Vec<_> = own.iter().filter(|name| !part.contains(&format!("`{name}`"))).collect();
    assert!(missing.is_empty(), "not in DATA-LAYER.md, 4.3: {missing:?}");
}
