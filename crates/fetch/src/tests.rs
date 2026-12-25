//! The rules, against servers that the tests start on 127.0.0.1. No test asks the web.
#![allow(clippy::unwrap_used)]

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};

use crate::catalogue::{Catalogue, State};
use crate::fetch::{Outcome, Report, fetch, stated_sizes};
use crate::plan::{FileWish, Wish, near, plan, resolve};
use crate::time::{Clock, retry_after, text};
use crate::unpack::unpack;
use crate::visit::Options;
use crate::{Error, Result};

/// A server that notes every request. `answer` gets method and path, and returns the whole answer.
struct Server {
    host: String,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Server {
    fn new(answer: impl Fn(&str, &str) -> Vec<u8> + Send + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let host = listener.local_addr().unwrap().to_string();
        let asked = Arc::new(Mutex::new(Vec::new()));
        let notes = Arc::clone(&asked);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut lines = Vec::new();
                for line in BufReader::new(stream.try_clone().unwrap()).lines() {
                    match line {
                        Ok(line) if !line.is_empty() => lines.push(line),
                        _ => break,
                    }
                }
                let Some(first) = lines.first().cloned() else { continue };
                notes.lock().unwrap().push(lines.join("\n"));
                let mut words = first.split(' ');
                let (method, path) = (words.next().unwrap(), words.next().unwrap());
                let mut whole = answer(method, path);
                if method == "HEAD" {
                    let end = whole.windows(4).position(|four| four == b"\r\n\r\n").unwrap() + 4;
                    whole.truncate(end);
                }
                let _ = stream.write_all(&whole);
            }
        });
        Self { host, asked }
    }

    /// First lines of the requests, without the version of HTTP.
    fn asked(&self) -> Vec<String> {
        let asked = self.asked.lock().unwrap();
        asked.iter().map(|one| one.lines().next().unwrap().trim_end_matches(" HTTP/1.1").to_owned()).collect()
    }
}

fn answer(status: &str, headers: &str, body: &[u8]) -> Vec<u8> {
    let head =
        format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n", body.len());
    [head.as_bytes(), body].concat()
}

fn ok(body: &[u8]) -> Vec<u8> {
    answer("200 OK", "", body)
}

fn missing() -> Vec<u8> {
    answer("404 Not Found", "", b"")
}

/// Time that only passes when somebody waits.
struct Still {
    now: Cell<u64>,
    waits: RefCell<Vec<u64>>,
}

impl Still {
    fn new() -> Self {
        // 2026-12-25T00:00:00Z
        Self { now: Cell::new(1_798_156_800), waits: RefCell::default() }
    }
}

impl Clock for Still {
    fn now(&self) -> u64 {
        self.now.get()
    }
    fn sleep(&self, time: Duration) {
        self.now.set(self.now.get() + time.as_secs());
        self.waits.borrow_mut().push(time.as_secs());
    }
}

/// A folder, a clock, and a catalogue with one data set for each path.
struct Bench {
    folder: PathBuf,
    clock: Still,
    options: Options,
    catalogue: Value,
}

impl Bench {
    fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let folder = std::env::temp_dir().join(format!("landsurvey-fetch-{}-{count}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let options = Options::new(folder.join("shared"));
        let catalogue = json!({"form": 1, "made_from": "test", "servers": [], "sets": [], "needs": [],
            "terms": {"t": {"text": "cite", "address": "a", "duty": "d"}}});
        Self { folder, clock: Still::new(), options, catalogue }
    }

    fn server(&mut self, host: &str, state: &str) -> &mut Self {
        self.catalogue["servers"]
            .as_array_mut()
            .unwrap()
            .push(json!({"host": host, "state": state, "reason": "why"}));
        self
    }

    fn set(&mut self, id: &str, host: &str, path: &str, state: &str) -> &mut Self {
        self.catalogue["sets"].as_array_mut().unwrap().push(json!({"id": id, "title": id, "what": "test",
            "address": format!("http://{host}{path}"), "name": id, "state": state, "terms": "t",
            "format": "text", "research": "none"}));
        self
    }

    fn run(&self, ids: &[&str]) -> Result<Report> {
        let catalogue = Catalogue::read(&self.catalogue.to_string()).unwrap();
        let wishes: Vec<_> =
            ids.iter().map(|id| FileWish { set: (*id).into(), ..FileWish::default() }).collect();
        fetch(&catalogue, &wishes, &self.folder.join("out"), &self.options, &self.clock)
    }

    /// The error of each file, or "fetched" and "there".
    fn outcomes(&self, ids: &[&str]) -> Vec<&'static str> {
        let word = |result: &Result<(Outcome, Value)>| match result {
            Ok((Outcome::Fetched, _)) => "fetched",
            Ok((Outcome::AlreadyThere, _)) => "there",
            Err(error) => error.name(),
        };
        self.run(ids).unwrap().files.iter().map(|file| word(&file.result)).collect()
    }

    fn names(&self) -> Vec<String> {
        let entries = std::fs::read_dir(self.folder.join("out")).unwrap();
        let mut names: Vec<_> = entries.map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

fn open_bench(answer: impl Fn(&str, &str) -> Vec<u8> + Send + 'static) -> (Bench, Server) {
    let server = Server::new(answer);
    let mut bench = Bench::new();
    bench.server(&server.host, "may-fetch").set("a", &server.host, "/a", "may-fetch");
    bench.set("b", &server.host, "/b", "may-fetch");
    (bench, server)
}

#[test]
fn a_file_comes_with_its_record_and_only_once() {
    let (bench, server) = open_bench(|_, path| if path == "/a" { ok(b"hello") } else { missing() });
    assert_eq!(bench.outcomes(&["a"]), ["fetched"]);
    // robots.txt first, then the size, then the file.
    assert_eq!(server.asked(), ["GET /robots.txt", "HEAD /a", "GET /a"]);
    assert_eq!(bench.names(), ["a", "a.fetched.json"]);
    let record: Value =
        serde_json::from_slice(&std::fs::read(bench.folder.join("out/a.fetched.json")).unwrap()).unwrap();
    let hash = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    assert_eq!((&record["sha256"], &record["size"]), (&json!(hash), &json!(5)));
    assert_eq!(record["address"], format!("http://{}/a", server.host));
    assert_eq!((&record["state"], &record["terms_accepted"]), (&json!("may-fetch"), &Value::Null));
    assert_eq!(record["terms"]["text"], "cite");
    assert_eq!(record["file_add"]["fetched"], "2026-12-25");
    // Again: the server is not asked. A changed file is not overwritten.
    assert_eq!(bench.outcomes(&["a"]), ["there"]);
    std::fs::write(bench.folder.join("out/a"), "mine").unwrap();
    assert_eq!(bench.outcomes(&["a"]), ["file-in-the-way"]);
    assert_eq!(std::fs::read(bench.folder.join("out/a")).unwrap(), b"mine");
    assert_eq!(server.asked().len(), 3);
}

#[test]
fn a_request_says_program_and_version_and_no_more() {
    let (bench, server) = open_bench(|_, _| ok(b"x"));
    bench.outcomes(&["a"]);
    for request in server.asked.lock().unwrap().iter() {
        let mut headers: Vec<String> = request.lines().skip(1).map(str::to_ascii_lowercase).collect();
        headers.sort();
        let expected = [
            "accept: */*".to_owned(),
            format!("host: {}", server.host),
            concat!("user-agent: landsurvey/", env!("CARGO_PKG_VERSION")).to_owned(),
        ];
        // `connection: close` says nothing of anybody.
        headers.retain(|header| header != "connection: close");
        assert_eq!(headers, expected);
    }
}

#[test]
fn pauses_and_retry_after_are_kept() {
    let (mut bench, _server) = open_bench(|_, path| match path {
        "/a" => answer("200 OK", "Retry-After: 40\r\n", b"x"),
        "/b" => ok(b"x"),
        _ => missing(),
    });
    assert_eq!(bench.outcomes(&["a"]), ["fetched"]);
    // The second of rounding is on the safe side.
    assert_eq!(*bench.clock.waits.borrow(), [16, 41]);
    // The next run waits too: the pause belongs to the computer, not to the run.
    bench.clock.waits.borrow_mut().clear();
    assert_eq!(bench.outcomes(&["b"]), ["fetched"]);
    assert_eq!(*bench.clock.waits.borrow(), [15, 16, 16]);
    bench.options.pause = Duration::from_millis(999);
    assert_eq!(bench.run(&["b"]).unwrap_err().name(), "out-of-range");
    bench.options.pause = Duration::from_secs(1);
    bench.options.file_limit += 1;
    assert_eq!(bench.run(&["b"]).unwrap_err().name(), "out-of-range");
}

#[test]
fn a_long_wait_ends_the_server_for_the_run() {
    let (bench, server) =
        open_bench(
            |_, path| if path == "/a" { answer("503 Busy", "Retry-After: 7200\r\n", b"") } else { missing() },
        );
    assert_eq!(bench.outcomes(&["a", "b"]), ["server-error", "server-error"]);
    assert_eq!(server.asked().len(), 2);
}

#[test]
fn robots_txt_bars_us_ai_agents_and_whole_servers() {
    for (robots, expected) in [
        (ok(b"User-agent: *\nDisallow: /a"), ["barred-by-robots", "fetched"]),
        (ok(b"User-agent: *\nDisallow:\n\nUser-agent: ClaudeBot\nDisallow: /"), ["barred-by-robots"; 2]),
        (answer("403 Forbidden", "", b""), ["robots-refused"; 2]),
        (answer("500 Oh", "", b""), ["robots-unreadable"; 2]),
        (missing(), ["fetched"; 2]),
    ] {
        let (bench, server) =
            open_bench(move |_, path| if path == "/robots.txt" { robots.clone() } else { ok(b"x") });
        assert_eq!(bench.outcomes(&["a", "b"]), expected);
        let asked = server.asked();
        assert_eq!(asked.iter().filter(|one| one.contains("robots")).count(), 1, "once in a run");
        let files = expected.iter().filter(|word| **word == "fetched").count();
        assert_eq!(asked.len(), 1 + 2 * files);
    }
}

#[test]
fn a_refusal_ends_the_server_and_later_runs_know_it() {
    for (status, name) in [("403 Forbidden", "refused"), ("429 Too Many", "too-many-requests")] {
        let (bench, server) =
            open_bench(move |_, path| if path == "/a" { answer(status, "", b"") } else { ok(b"x") });
        assert_eq!(bench.outcomes(&["a", "b"]), [name, name]);
        assert_eq!(server.asked().len(), 2);
        assert!(bench.names().contains(&"landsurvey-refusals.json".to_owned()));
        // A 403 closes the address, a 429 the server for a day.
        let b = if status.starts_with("403") { "fetched" } else { "refused-before" };
        assert_eq!(bench.outcomes(&["a", "b"]), ["refused-before", b]);
        bench.clock.now.set(bench.clock.now.get() + 90_000);
        if status.starts_with("429") {
            assert_eq!(bench.outcomes(&["a"]), [name]);
            // The second one closes it for good.
            bench.clock.now.set(bench.clock.now.get() + 90_000_000);
        }
        assert_eq!(bench.outcomes(&["a"]), ["refused-before"]);
    }
}

#[test]
fn a_redirect_to_another_server_is_a_new_server() {
    let other = Server::new(|_, path| match path {
        "/robots.txt" => ok(b"User-agent: *\nDisallow: /barred"),
        _ => ok(b"there"),
    });
    for (state, target, expected) in [
        ("may-fetch", "/x", "fetched"),
        ("may-fetch", "/barred", "barred-by-robots"),
        ("closed", "/x", "closed"),
        ("needs-account", "/x", "needs-account"),
        ("terms-to-accept", "/x", "terms-not-accepted"),
        ("", "/x", "unknown-server"),
    ] {
        let to = format!("Location: http://{}{target}\r\n", other.host);
        let (mut bench, _server) =
            open_bench(move |_, path| if path == "/a" { answer("302 Found", &to, b"") } else { missing() });
        if !state.is_empty() {
            bench.server(&other.host, state);
        }
        let before = other.asked().len();
        assert_eq!(bench.outcomes(&["a"]), [expected], "{state} {target}");
        let asked = other.asked().split_off(before);
        match expected {
            "fetched" => assert_eq!(asked, ["GET /robots.txt", "HEAD /x", "GET /x"]),
            "barred-by-robots" => assert_eq!(asked, ["GET /robots.txt"]),
            _ => assert!(asked.is_empty(), "{asked:?}"),
        }
    }
    for (to, expected) in [
        ("Location: /a\r\n", "too-many-redirects"),
        ("Location: ftp://x/a\r\n", "not-https"),
        ("Location: http://192.0.2.1/a\r\n", "not-https"),
        ("Location: /../a\r\n", "bad-address"),
    ] {
        let (bench, _server) =
            open_bench(move |_, path| if path == "/a" { answer("302 Found", to, b"") } else { missing() });
        assert_eq!(bench.outcomes(&["a"]), [expected], "{to}");
    }
}

#[test]
fn a_size_that_lies_is_found_and_nothing_is_kept() {
    // HEAD says 3; GET says 9, or says nothing and sends 9, or says 3 and sends 2.
    let bodies: [&[u8]; 3] = [
        b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: close\r\n\r\n123456789",
        b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n123456789",
        b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\n12",
    ];
    for body in bodies {
        let (bench, _server) = open_bench(move |method, path| match (method, path) {
            (_, "/robots.txt") => missing(),
            ("HEAD", _) => ok(b"123"),
            _ => body.to_vec(),
        });
        let outcome = bench.outcomes(&["a"]);
        assert!(["size-differs", "no-connection"].contains(&outcome[0]), "{outcome:?}");
        assert!(bench.names().is_empty(), "{:?}", bench.names());
    }
}

#[test]
fn limits_give_way_only_to_a_named_yes() {
    let (mut bench, _server) =
        open_bench(|_, path| if path == "/robots.txt" { missing() } else { ok(&[7; 600]) });
    bench.options.file_limit = 500;
    assert_eq!(bench.outcomes(&["a", "b"]), ["file-too-large"; 2]);
    bench.options.accept_large = BTreeSet::from(["a".to_owned()]);
    assert_eq!(bench.outcomes(&["a", "b"]), ["fetched", "file-too-large"]);
    bench.options.file_limit = 1000;
    bench.options.run_limit = 500;
    assert_eq!(bench.run(&["b"]).unwrap_err().name(), "run-too-large");
    bench.options.accept_run_bytes = Some(600);
    assert_eq!(bench.outcomes(&["b"]), ["fetched"]);

    // No size is stated at all: reading stops at the limit.
    let (mut bench, _server) = open_bench(|method, path| match (method, path) {
        (_, "/robots.txt") => missing(),
        ("HEAD", _) => b"HTTP/1.1 405 No\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
        _ => [b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n".as_slice(), &[7; 600]].concat(),
    });
    bench.options.file_limit = 500;
    assert_eq!(bench.outcomes(&["a"]), ["file-too-large"]);
    assert!(bench.names().is_empty());
}

#[test]
fn states_bind_before_any_request() {
    let (mut bench, server) = open_bench(|_, path| if path == "/robots.txt" { missing() } else { ok(b"x") });
    let host = server.host.clone();
    bench.set("c", &host, "/c", "closed").set("n", &host, "/n", "needs-account");
    bench.set("t", &host, "/t", "terms-to-accept");
    // Whatever the caller says.
    bench.options.accept_terms = BTreeSet::from(["c".to_owned(), "n".to_owned()]);
    assert_eq!(bench.run(&["a", "c"]).unwrap_err().name(), "closed");
    assert_eq!(bench.run(&["n"]).unwrap_err().name(), "needs-account");
    assert_eq!(bench.run(&["a"]).unwrap_err().name(), "needless-answer");
    bench.options.accept_terms.clear();
    assert_eq!(bench.run(&["a", "t"]).unwrap_err().name(), "terms-not-accepted");
    assert!(server.asked().is_empty());
    bench.options.accept_terms = BTreeSet::from(["t".to_owned()]);
    let report = bench.run(&["t"]).unwrap();
    let (_, record) = report.files[0].result.as_ref().unwrap();
    assert_eq!(
        record["terms_accepted"],
        json!({"data_set": "t", "answer": "yes", "at": record["fetched_at"]})
    );
}

#[test]
fn a_known_hash_is_compared_and_sizes_can_be_asked_alone() {
    let (mut bench, server) = open_bench(|_, path| if path == "/robots.txt" { missing() } else { ok(b"x") });
    bench.catalogue["sets"][0]["sha256"] = json!("00");
    assert_eq!(bench.outcomes(&["a"]), ["other-content"]);
    assert!(bench.names().is_empty());
    let catalogue = Catalogue::read(&bench.catalogue.to_string()).unwrap();
    let wish = [FileWish { set: "b".into(), ..FileWish::default() }];
    let sizes = stated_sizes(&catalogue, &wish, &bench.options, &bench.clock).unwrap();
    assert_eq!(sizes, [("b".to_owned(), Ok(Some(1)))]);
    assert_eq!(server.asked().last().unwrap(), "HEAD /b");
}

#[test]
fn two_runs_do_not_ask_one_server_together() {
    let (bench, server) = open_bench(|_, _| ok(b"x"));
    std::fs::create_dir_all(&bench.options.shared).unwrap();
    let path = bench.options.shared.join(format!("{}.txt", server.host.replace(':', "_")));
    let other = std::fs::File::create(path).unwrap();
    other.lock().unwrap();
    assert_eq!(bench.outcomes(&["a"]), ["server-busy"]);
    assert!(server.asked().is_empty());
}

fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut packed = Vec::new();
    flate2::read::GzEncoder::new(bytes, flate2::Compression::best()).read_to_end(&mut packed).unwrap();
    packed
}

/// A zip with stored files.
fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let (mut all, mut list) = (Vec::new(), Vec::new());
    for (name, body) in files {
        let mut crc = flate2::Crc::new();
        crc.update(body);
        let size = (body.len() as u32).to_le_bytes();
        let middle = [
            &[0; 8][..],
            &crc.sum().to_le_bytes(),
            &size,
            &size,
            &(name.len() as u16).to_le_bytes(),
            &[0; 2],
        ]
        .concat();
        let at = (all.len() as u32).to_le_bytes();
        list.extend([b"PK\x01\x02\x14\0\x14\0", &middle[..], &[0; 10], &at, name.as_bytes()].concat());
        all.extend([b"PK\x03\x04\x14\0", &middle[..], name.as_bytes(), body].concat());
    }
    let count = (files.len() as u16).to_le_bytes();
    let (size, at) = ((list.len() as u32).to_le_bytes(), (all.len() as u32).to_le_bytes());
    let end = [b"PK\x05\x06\0\0\0\0", &count[..], &count, &size, &at, &[0; 2]].concat();
    [all, list, end].concat()
}

#[test]
fn packed_files_that_explode_or_climb_do_no_harm() {
    let bench = Bench::new();
    let (from, to) = (bench.folder.join("packed"), bench.folder.join("plain"));
    let mut run = |bytes: &[u8], member: Option<&str>, limit: u64| {
        std::fs::write(&from, bytes).unwrap();
        let done =
            unpack(&from, member, limit, &to).map(|(_, size)| size).map_err(|error: Error| error.name());
        assert_eq!(to.exists(), done.is_ok());
        let _ = std::fs::remove_file(&to);
        done
    };
    let good = gzip(b"hello hello hello");
    assert_eq!(run(&good, None, 1000), Ok(17));
    assert_eq!(run(&good, None, 16), Err("unpacks-too-large"));
    // 20 MB of zeros become 20 kB.
    assert_eq!(run(&gzip(&vec![0; 20_000_000]), None, 1 << 30), Err("unpacks-too-large"));
    assert_eq!(run(&good[..good.len() - 9], None, 1000), Err("damaged-archive"));

    let climbing = zip(&[("../../evil.TXT", b"text"), ("other.dat", b"no")]);
    assert_eq!(run(&climbing, Some(".txt"), 1000), Ok(4));
    assert!(!bench.folder.join("../../evil.TXT").exists());
    assert_eq!(run(&climbing, Some(".txt"), 3), Err("unpacks-too-large"));
    assert_eq!(run(&climbing, Some(".cof"), 1000), Err("unexpected-archive"));
    let mut wrong = climbing.clone();
    let at = wrong.windows(4).position(|four| four == b"text").unwrap();
    wrong[at] = b'T';
    assert_eq!(run(&wrong, Some(".txt"), 1000), Err("damaged-archive"));
    assert_eq!(run(b"no zip", Some(".txt"), 1000), Err("damaged-archive"));
}

#[test]
fn an_unpacked_file_lies_beside_the_packed_one_under_our_name() {
    let packed = zip(&[("folder/../WMM.COF", b"model")]);
    let (mut bench, _server) =
        open_bench(move |_, path| if path == "/robots.txt" { missing() } else { ok(&packed) });
    bench.catalogue["sets"][0]["member"] = json!({"ends_with": "wmm.cof", "name": "ours.cof"});
    let report = bench.run(&["a"]).unwrap();
    assert!(report.files[0].warning.is_none());
    assert_eq!(bench.names(), ["a", "a.fetched.json", "ours.cof"]);
    let (_, record) = report.files[0].result.as_ref().unwrap();
    assert_eq!(record["unpacked"]["file_add"]["path"], "ours.cof");
}

#[test]
fn every_data_set_that_ships_has_terms_a_state_and_a_server() {
    let catalogue = Catalogue::built_in().unwrap();
    let mut ids = BTreeSet::new();
    for set in &catalogue.sets {
        assert!(ids.insert(&set.id), "{} twice", set.id);
        let terms = catalogue.terms_of(set).unwrap();
        assert!(!terms.text.is_empty() && !terms.address.is_empty() && !terms.duty.is_empty(), "{}", set.id);
        assert_eq!(set.reason.is_none(), set.state == State::MayFetch, "{}: a reason", set.id);
        let wish = FileWish {
            set: set.id.clone(),
            date: set.needs().contains(&"date").then(|| "2026-12-01".into()),
            station: set.needs().contains(&"station").then(|| "P473".into()),
            state: set.needs().contains(&"state").then(|| "ca".into()),
            pid: set.needs().contains(&"pid").then(|| "dx1234".into()),
            component: set.components.first().cloned(),
        };
        let file = resolve(&catalogue, &wish);
        if matches!(set.state, State::Closed | State::NeedsAccount) {
            assert_eq!(file.unwrap_err().name(), set.state.word(), "{}", set.id);
            continue;
        }
        let file = file.unwrap();
        assert!(!file.name.contains(['/', '\\', '{', ':', '?']), "{}", file.name);
        let host = file.address.strip_prefix("https://").unwrap().split('/').next().unwrap();
        let server = catalogue.servers.iter().find(|server| server.host == host).unwrap();
        assert!(server.state == State::MayFetch || server.state == set.state, "{}: {host}", set.id);
    }
    for need in &catalogue.needs {
        assert!(need.sets.iter().all(|set| ids.contains(set)), "{}", need.name);
    }
    for server in catalogue.servers.iter().filter(|server| server.host.contains("igs.org")) {
        assert_eq!(server.state, State::Closed);
    }
    // Without terms or without a state it is no catalogue.
    let whole: Value = serde_json::from_str(include_str!("../data/catalogue.json")).unwrap();
    for field in ["terms", "state"] {
        let mut broken = whole.clone();
        broken["sets"][0].as_object_mut().unwrap().remove(field);
        assert_eq!(Catalogue::read(&broken.to_string()).unwrap_err().name(), "damaged-catalogue");
    }
}

/// The addresses that `docs/research/data/catalogue.json` gives for its examples.
#[test]
fn addresses_are_those_of_the_research_catalogue() {
    let catalogue = Catalogue::built_in().unwrap();
    let wish = |set: &str, date: &str, station: Option<&str>| FileWish {
        set: set.into(),
        date: Some(date.into()),
        station: station.map(Into::into),
        ..FileWish::default()
    };
    for (wish, address) in [
        (
            wish("cors-observations", "2026-12-01", Some("AB02")),
            "https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/335/ab02/ab023350.26d.gz",
        ),
        (
            wish("broadcast-gps", "2026-12-01", None),
            "https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/335/brdc3350.26n.gz",
        ),
        (
            wish("igs-orbits-final", "2026-12-01", None),
            "https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/335/IGS0OPSFIN_20263350000_01D_15M_ORB.SP3.gz",
        ),
        (
            wish("code-orbits-final", "2026-12-01", None),
            "https://zhw-b.s3.cloud.switch.ch/aiub/CODE/2026/COD0OPSFIN_20263350000_01D_05M_ORB.SP3.gz",
        ),
    ] {
        assert_eq!(resolve(&catalogue, &wish).unwrap().address, address);
    }
    for (date, station) in
        [("2026-02-30", "ab02"), ("2026-12-1", "ab02"), ("2026-12-01", "../x"), ("2026-12-01", "ab2")]
    {
        let error = resolve(&catalogue, &wish("cors-observations", date, Some(station))).unwrap_err();
        assert_eq!(error.name(), "unreadable-part", "{date} {station}");
    }
    let error =
        resolve(&catalogue, &FileWish { set: "broadcast-gps".into(), ..FileWish::default() }).unwrap_err();
    assert_eq!(error.name(), "missing-part");
}

#[test]
fn a_need_lists_what_is_left_out() {
    let catalogue = Catalogue::built_in().unwrap();
    let wish = Wish { need: Some("precise-orbits".into()), ..Wish::default() };
    let made = plan(&catalogue, &wish).unwrap();
    let names: Vec<&str> = made.files.iter().map(|file| file.name.as_str()).collect();
    assert_eq!(names, ["i20.atx"]);
    assert!(made.left_out.iter().any(|left| left.state == State::NeedsAccount));
    assert!(made.left_out.iter().any(|left| left.state == State::Closed));
    let paris = Wish { sets: vec!["geoid18-conus".into()], place: Some((48.9, 2.3)), ..Wish::default() };
    assert_eq!(plan(&catalogue, &paris).unwrap_err().name(), "outside-coverage");
    assert_eq!(plan(&catalogue, &Wish::default()).unwrap_err().name(), "nothing-chosen");
    let many = Wish {
        sets: vec!["cors-coordinates".into()],
        stations: (0..101).map(|number| format!("a{number:03}")).collect(),
        ..Wish::default()
    };
    assert_eq!(plan(&catalogue, &many).unwrap_err().name(), "too-many-files");
}

#[test]
fn stations_near_a_place() {
    // Lines of our own in the form of the lists of NGS.
    let list = " SITE   EPOCH       Latitude\n\
        AAAA  2010.00  34  0  0.00000 N  118  0  0.00000 W   100.000    1.0    1.0    1.0    US      CA      Operational\n\
        BBBB  2010.00  34 30  0.00000 N  118  0  0.00000 W   100.000    1.0    1.0    1.0    US      CA      Operational\n\
        CCCC  2010.00  34  0  0.00000 N  118  0  1.00000 W   100.000    1.0    1.0    1.0    US      CA  Non-Operational\n";
    let found = near(list, (34.0, -118.0), 5).unwrap();
    let words: Vec<_> = found.iter().map(|near| (near.station.as_str(), near.about_km)).collect();
    assert_eq!(words, [("aaaa", 0.0), ("bbbb", 55.6)]);
    assert_eq!(near("nothing", (0.0, 0.0), 1).unwrap_err().name(), "unreadable-station-list");
}

#[test]
fn times_are_written_and_read() {
    let now = Still::new().now();
    assert_eq!(text(now + 3661), "2026-12-25T01:01:01Z");
    assert_eq!(retry_after(" 120 ", now), Some(120));
    assert_eq!(retry_after("Fri, 25 Dec 2026 00:02:00 GMT", now), Some(120));
    assert_eq!(retry_after("Fri, 25 Dec 2020 00:02:00 GMT", now), None.or(Some(0)));
    assert_eq!(retry_after("soon", now), None);
}

#[test]
fn the_code_keeps_what_the_readme_says() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name == "tests.rs" {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let code = source.split("#[cfg(test)]\nmod tests {").next().unwrap().replace("\r\n", "\n");
        // Nothing can turn the check of certificates off, start a program, read the clock or print.
        for word in ["disable_verification", "danger", "std::process", "SystemTime", "println!", "std::net"] {
            assert!(!code.contains(word), "{name}: {word}");
        }
        assert_eq!(code.contains("ureq::"), name == "http.rs", "{name}");
        assert_eq!(code.contains("sha2::"), name == "hash.rs", "{name}");
    }
}
