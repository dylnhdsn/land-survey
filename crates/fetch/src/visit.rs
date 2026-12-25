//! Asks servers by the rules: state, robots.txt, one request at a time, pauses, refusals, redirects.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::catalogue::{Catalogue, DataSet, State};
use crate::error::{Error, Result};
use crate::http::{Address, Answer, Client};
use crate::robots::Robots;
use crate::time::{Clock, retry_after, text};

/// The pause between two requests to one server, when the caller names none.
pub const PAUSE: Duration = Duration::from_secs(15);
const SHORTEST_PAUSE: Duration = Duration::from_secs(1);
/// The most bytes of one file without a yes of the caller that names it.
pub const FILE_LIMIT_BYTES: u64 = 100_000_000;
/// The most bytes of one run without a yes of the caller.
pub const RUN_LIMIT_BYTES: u64 = 1_000_000_000;
/// A server that asks for a longer wait is left alone for this run.
const LONGEST_WAIT: u64 = 600;
const MOST_REDIRECTS: usize = 5;
const DAY: u64 = 86_400;

/// What the caller decides. Nothing here opens a data set that is closed or needs an account.
#[derive(Debug, Clone)]
pub struct Options {
    /// The pause between two requests to one server, 1 s or more.
    pub pause: Duration,
    /// The most bytes of one file; lower than [`FILE_LIMIT_BYTES`] or equal.
    pub file_limit: u64,
    /// The most bytes of the run; lower than [`RUN_LIMIT_BYTES`] or equal.
    pub run_limit: u64,
    /// Files, by the names of the plan, that may be larger than `file_limit`.
    pub accept_large: BTreeSet<String>,
    /// A total above `run_limit` that the caller accepts.
    pub accept_run_bytes: Option<u64>,
    /// Data sets whose terms the caller has accepted.
    pub accept_terms: BTreeSet<String>,
    /// Whether packed files are unpacked too, beside the packed one.
    pub unpack: bool,
    /// A folder for this computer in which runs see each other: one small file for each server.
    pub shared: PathBuf,
}

impl Options {
    /// The defaults, with a folder in which the runs of this computer see each other.
    #[must_use]
    pub fn new(shared: PathBuf) -> Self {
        Self {
            pause: PAUSE,
            file_limit: FILE_LIMIT_BYTES,
            run_limit: RUN_LIMIT_BYTES,
            accept_large: BTreeSet::new(),
            accept_run_bytes: None,
            accept_terms: BTreeSet::new(),
            unpack: true,
            shared,
        }
    }

    pub(crate) fn check(&self) -> Result<()> {
        if self.pause < SHORTEST_PAUSE || self.pause > Duration::from_secs(3600) {
            return Err(Error::new("out-of-range", "the pause must be 1 s to 3600 s"));
        }
        if self.file_limit > FILE_LIMIT_BYTES || self.run_limit > RUN_LIMIT_BYTES {
            return Err(Error::new("out-of-range", "a limit can only be lowered; name what may be larger"));
        }
        Ok(())
    }
}

/// A server said no. Kept beside the files, so that later runs know it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Refusal {
    pub(crate) server: String,
    pub(crate) address: String,
    pub(crate) status: u16,
    /// When, in UTC.
    pub(crate) at: String,
    /// Seconds since 1970 until which the server is left alone; empty: for good.
    pub(crate) until: Option<u64>,
}

struct Server {
    /// Held by this run as long as it lasts, so that no other run asks at the same time.
    lock: File,
    robots: Option<Robots>,
    ended: Option<Error>,
    next_at: u64,
}

pub(crate) struct Visit<'a> {
    catalogue: &'a Catalogue,
    options: &'a Options,
    clock: &'a dyn Clock,
    client: Client,
    servers: BTreeMap<String, Server>,
    pub(crate) refusals: Vec<Refusal>,
}

impl<'a> Visit<'a> {
    pub(crate) fn new(
        catalogue: &'a Catalogue,
        options: &'a Options,
        clock: &'a dyn Clock,
        refusals: Vec<Refusal>,
    ) -> Result<Self> {
        options.check()?;
        Ok(Self { catalogue, options, clock, client: Client::new(), servers: BTreeMap::new(), refusals })
    }

    /// Asks for a file of a data set and follows redirects by the rules. Returns the address that
    /// answered.
    pub(crate) fn ask(&mut self, set: &DataSet, address: &str, head: bool) -> Result<(Address, Answer)> {
        let mut address = Address::read(address)?;
        for _ in 0..=MOST_REDIRECTS {
            self.may_ask(set, &address)?;
            let answer = self.send(&address, head)?;
            match answer.status {
                301 | 302 | 303 | 307 | 308 => {
                    let location = answer.location.unwrap_or_default();
                    address = address.follow(&location)?;
                }
                200..=299 => return Ok((address, answer)),
                // A server that does not know HEAD states no size.
                405 | 501 if head => return Ok((address, Answer { length: None, ..answer })),
                404 | 410 => {
                    return Err(Error::new("not-found", format!("{}: {}", answer.status, address.text())));
                }
                status => return Err(Error::new("server-error", format!("{status}: {}", address.text()))),
            }
        }
        Err(Error::new("too-many-redirects", address.text()))
    }

    /// The state of the server, what earlier runs met, and robots.txt.
    fn may_ask(&mut self, set: &DataSet, address: &Address) -> Result<()> {
        let host = &address.host;
        let known = self.catalogue.servers.iter().find(|server| server.host == *host);
        let known = known.ok_or_else(|| Error::new("unknown-server", host.clone()))?;
        let refused = |name| Err(Error::new(name, format!("{host}: {}", known.reason)));
        match known.state {
            State::MayFetch => {}
            State::TermsToAccept
                if set.state == State::TermsToAccept && self.options.accept_terms.contains(&set.id) => {}
            State::TermsToAccept => return refused("terms-not-accepted"),
            State::NeedsAccount => return refused("needs-account"),
            State::Closed => return refused("closed"),
        }
        let now = self.clock.now();
        let stops = self.refusals.iter().filter(|refusal| refusal.server == *host).find(|refusal| {
            match refusal.until {
                Some(until) => now < until,
                None => {
                    refusal.status == 429
                        || refusal.address == address.text()
                        || refusal.address.ends_with("/robots.txt")
                }
            }
        });
        if let Some(refusal) = stops
            && !self.servers.contains_key(host)
        {
            let message = format!("{} at {}: {}", refusal.status, refusal.at, refusal.address);
            return Err(Error::new("refused-before", message));
        }
        if !self.servers.contains_key(host) {
            let server = self.open(host)?;
            self.servers.insert(host.clone(), server);
        }
        if let Some(ended) = self.servers.get(host).and_then(|server| server.ended.clone()) {
            return Err(ended);
        }
        if self.servers.get(host).is_some_and(|server| server.robots.is_none()) {
            let robots = self.robots(address);
            let Some(server) = self.servers.get_mut(host) else { return Ok(()) };
            match robots {
                Ok(robots) => server.robots = Some(robots),
                Err(error) => {
                    server.ended = Some(error.clone());
                    return Err(error);
                }
            }
        }
        let robots = self.servers.get(host).and_then(|server| server.robots.as_ref());
        if robots.is_some_and(|robots| robots.allows(&address.path)) {
            Ok(())
        } else {
            Err(Error::new("barred-by-robots", format!("robots.txt of {host} bars {}", address.path)))
        }
    }

    /// Takes the server for this run, and reads when it was asked last.
    fn open(&self, host: &str) -> Result<Server> {
        let files = |error: std::io::Error| Error::files(&error);
        std::fs::create_dir_all(&self.options.shared).map_err(files)?;
        let name = host.replace(|sign: char| !sign.is_ascii_alphanumeric() && sign != '.', "_");
        let path = self.options.shared.join(format!("{name}.txt"));
        let mut lock =
            File::options().read(true).write(true).create(true).truncate(false).open(path).map_err(files)?;
        if lock.try_lock().is_err() {
            return Err(Error::new("server-busy", host));
        }
        let mut last = String::new();
        // What cannot be read counts as never asked.
        let _ = lock.read_to_string(&mut last);
        let last = last.trim().parse::<u64>().unwrap_or(0).min(self.clock.now());
        Ok(Server { lock, robots: None, ended: None, next_at: last + self.options.pause.as_secs().max(1) })
    }

    fn robots(&mut self, address: &Address) -> Result<Robots> {
        let mut at = address.with_path("/robots.txt");
        for _ in 0..=MOST_REDIRECTS {
            let answer = self.send(&at, false).map_err(|error| match error.name() {
                "refused" => Error::new("robots-refused", error.to_string()),
                _ => error,
            })?;
            match answer.status {
                200..=299 => {
                    let mut bytes = Vec::new();
                    let read = answer.body.take(512 * 1024).read_to_end(&mut bytes);
                    read.map_err(|error| Error::new("robots-unreadable", error.to_string()))?;
                    return Ok(Robots::read(&String::from_utf8_lossy(&bytes)));
                }
                301 | 302 | 303 | 307 | 308 => {
                    let next = at.follow(&answer.location.unwrap_or_default())?;
                    if next.host != at.host {
                        let message = format!("robots.txt of {} lies at {}", at.host, next.host);
                        return Err(Error::new("robots-unreadable", message));
                    }
                    at = next;
                }
                // There is none, so nothing is barred (RFC 9309, 2.3.1.3).
                400..=499 => return Ok(Robots::default()),
                status => return Err(Error::new("robots-unreadable", format!("{status} from {}", at.host))),
            }
        }
        Err(Error::new("robots-unreadable", format!("redirects without end at {}", at.host)))
    }

    /// Waits for the turn of the server and sends one request. A refusal ends the server.
    fn send(&mut self, address: &Address, head: bool) -> Result<Answer> {
        let Some(server) = self.servers.get_mut(&address.host) else {
            return Err(Error::new("unknown-server", address.host.clone()));
        };
        let wait = server.next_at.saturating_sub(self.clock.now());
        if wait > LONGEST_WAIT {
            let error = Error::new("server-error", format!("{} asks to wait {wait} s", address.host));
            server.ended = Some(error.clone());
            return Err(error);
        }
        if wait > 0 {
            self.clock.sleep(Duration::from_secs(wait));
        }
        let answer = self.client.ask(head, address);
        let now = self.clock.now();
        let note = server.lock.set_len(0).and_then(|()| server.lock.seek(SeekFrom::Start(0)));
        let _ = note.and_then(|_| server.lock.write_all(now.to_string().as_bytes()));
        let asked = answer.as_ref().ok().and_then(|answer| answer.retry_after.as_deref());
        let asked = asked.and_then(|value| retry_after(value, now)).unwrap_or(0);
        let delay = server.robots.as_ref().map_or(0, |robots| robots.delay);
        // Whole seconds, rounded up, so that a pause is never shorter than asked.
        let pause = self.options.pause.as_secs_f64().ceil() as u64;
        server.next_at = now.saturating_add(pause.max(delay).max(asked)).saturating_add(1);
        let answer = answer?;
        let (name, until) = match answer.status {
            401 | 403 => ("refused", None),
            429 => {
                let again = self.refusals.iter().any(|r| r.server == address.host && r.status == 429);
                ("too-many-requests", (!again).then(|| now.saturating_add(asked.max(DAY))))
            }
            _ => return Ok(answer),
        };
        let error = Error::new(name, format!("{} from {}", answer.status, address.text()));
        server.ended = Some(error.clone());
        self.refusals.push(Refusal {
            server: address.host.clone(),
            address: address.text(),
            status: answer.status,
            at: text(now),
            until,
        });
        Err(error)
    }
}
