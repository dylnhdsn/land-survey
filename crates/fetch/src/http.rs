//! One request over HTTPS. All calls to `ureq` are here.
//!
//! What `ureq` would do by itself is off: following redirects, proxies from the environment, and its
//! own name. It has no retries and, with our features, no cookies and no unpacking. Certificates are
//! checked by the system against its own store; nothing in this crate can turn that off.

use std::io::Read;
use std::time::Duration;

use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::error::{Error, Result};

/// The name that every request carries: program and version, nothing of the user or the computer.
pub const CLIENT_NAME: &str = concat!("landsurvey/", env!("CARGO_PKG_VERSION"));

/// An address taken apart. Only `https` exists; the tests also know `http` on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Address {
    pub(crate) host: String,
    /// Path with its query; it begins with `/`.
    pub(crate) path: String,
    scheme: &'static str,
}

impl Address {
    /// # Errors
    /// `not-https`, `bad-address`.
    pub(crate) fn read(text: &str) -> Result<Self> {
        let bad = |why: &str| Error::new("bad-address", format!("{why}: {}", text.escape_default()));
        #[cfg(test)]
        let (scheme, rest) = match text.strip_prefix("http://127.0.0.1:") {
            Some(_) => ("http", text.strip_prefix("http://")),
            None => ("https", text.strip_prefix("https://")),
        };
        #[cfg(not(test))]
        let (scheme, rest) = ("https", text.strip_prefix("https://"));
        let rest = rest.ok_or_else(|| Error::new("not-https", format!("{}", text.escape_default())))?;
        if !text.bytes().all(|byte| byte.is_ascii_graphic()) || text.contains(['\\', '"', '<', '>']) {
            return Err(bad("signs that do not belong into an address"));
        }
        let rest = rest.split('#').next().unwrap_or(rest);
        let end = rest.find(['/', '?']).unwrap_or(rest.len());
        let (host, path) = rest.split_at(end);
        let path = if path.starts_with('/') { path.to_owned() } else { format!("/{path}") };
        let port_ok = if cfg!(test) { host.contains(':') || host.contains('.') } else { !host.contains(':') };
        if host.is_empty() || host.contains('@') || !port_ok {
            return Err(bad("a server with a user, a port or no name"));
        }
        let before_query = path.split('?').next().unwrap_or("").to_ascii_lowercase().replace("%2e", ".");
        if before_query.split('/').any(|part| part == "." || part == "..") {
            return Err(bad("a path that climbs"));
        }
        Ok(Self { host: host.to_ascii_lowercase(), path, scheme })
    }

    /// Where a `Location` leads from here.
    pub(crate) fn follow(&self, location: &str) -> Result<Self> {
        if location.starts_with("//") {
            Self::read(&format!("{}:{location}", self.scheme))
        } else if location.starts_with('/') {
            Self::read(&format!("{}://{}{location}", self.scheme, self.host))
        } else {
            Self::read(location)
        }
    }

    pub(crate) fn with_path(&self, path: &str) -> Self {
        Self { path: path.to_owned(), ..self.clone() }
    }

    pub(crate) fn text(&self) -> String {
        format!("{}://{}{}", self.scheme, self.host, self.path)
    }
}

/// What a server answered.
pub(crate) struct Answer {
    pub(crate) status: u16,
    /// The stated size.
    pub(crate) length: Option<u64>,
    pub(crate) location: Option<String>,
    pub(crate) retry_after: Option<String>,
    pub(crate) body: Box<dyn Read>,
}

pub(crate) struct Client(ureq::Agent);

impl Client {
    pub(crate) fn new() -> Self {
        Self::with_roots(RootCerts::PlatformVerifier)
    }

    fn with_roots(roots: RootCerts) -> Self {
        let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(roots).build();
        let config = ureq::Agent::config_builder()
            .https_only(!cfg!(test))
            .http_status_as_error(false)
            .max_redirects(0)
            .proxy(None)
            .user_agent(CLIENT_NAME)
            .timeout_connect(Some(Duration::from_secs(30)))
            .timeout_recv_response(Some(Duration::from_secs(60)))
            .timeout_recv_body(Some(Duration::from_secs(30 * 60)))
            .max_idle_connections(0)
            .tls_config(tls)
            .build();
        Self(config.into())
    }

    /// Sends one request: `head` asks for the size only.
    pub(crate) fn ask(&self, head: bool, address: &Address) -> Result<Answer> {
        let text = address.text();
        let request = if head { self.0.head(&text) } else { self.0.get(&text) };
        let response = request.call().map_err(|error| {
            let name = match error {
                ureq::Error::NativeTls(_) | ureq::Error::Tls(_) => "certificate",
                _ => "no-connection",
            };
            Error::new(name, format!("{}: {error}", address.host))
        })?;
        let header = |name: &str| {
            response.headers().get(name).and_then(|value| value.to_str().ok()).map(str::to_owned)
        };
        Ok(Answer {
            status: response.status().as_u16(),
            length: header("content-length").and_then(|value| value.parse().ok()),
            location: header("location"),
            retry_after: header("retry-after"),
            body: Box::new(response.into_body().into_reader()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Child, Command, Stdio};

    #[test]
    fn addresses_are_read_strictly() {
        let name = |text: &str| Address::read(text).map(|a| a.text()).map_err(|error| error.name());
        assert_eq!(name("https://A.example/b?c=d#e").unwrap(), "https://a.example/b?c=d");
        assert_eq!(name("https://a.example").unwrap(), "https://a.example/");
        for text in ["http://a.example/", "ftp://a.example/", "file:///c:/x", "a.example"] {
            assert_eq!(name(text), Err("not-https"), "{text}");
        }
        for text in [
            "https://u@a.example/",
            "https:///x",
            "https://a.example/../x",
            "https://a.example/%2E%2e/x",
            "https://a.example/a b",
            "https://a.example/\u{e9}",
            "https://a.example\\x",
        ] {
            assert_eq!(name(text), Err("bad-address"), "{text}");
        }
        let here = Address::read("https://a.example/x/y").unwrap();
        assert_eq!(here.follow("//b.example/z").unwrap().text(), "https://b.example/z");
        assert_eq!(here.follow("/z").unwrap().text(), "https://a.example/z");
        assert_eq!(here.follow("http://a.example/z").unwrap_err().name(), "not-https");
    }

    struct Ended(Child);
    impl Drop for Ended {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// The check of certificates, against a server of the program `openssl` on this computer. Its
    /// certificate is made for this run and for the name `localhost`, and nobody vouches for it.
    #[test]
    fn a_certificate_that_nobody_vouches_for_is_refused() {
        let folder = std::env::temp_dir().join(format!("landsurvey-tls-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let openssl = |arguments: &[&str]| {
            let mut command = Command::new("openssl");
            command.args(arguments).current_dir(&folder);
            command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            command
        };
        let made = openssl(&[
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-keyout",
            "key.pem",
            "-out",
            "cert.pem",
            "-days",
            "2",
            "-subj",
            "/CN=localhost",
            "-addext",
            "subjectAltName=DNS:localhost",
        ])
        .status();
        if !made.is_ok_and(|status| status.success()) {
            println!("SKIPPED: no program openssl");
            return;
        }
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let accept = format!("127.0.0.1:{port}");
        let arguments =
            ["s_server", "-accept", &accept, "-key", "key.pem", "-cert", "cert.pem", "-www", "-quiet"];
        let _server = Ended(openssl(&arguments).spawn().unwrap());
        for _ in 0..100 {
            if std::net::TcpStream::connect(&accept).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let pem = std::fs::read(folder.join("cert.pem")).unwrap();
        let trusted = ureq::tls::Certificate::from_pem(&pem).unwrap();
        let of = |host: &str| Address { host: format!("{host}:{port}"), path: "/".into(), scheme: "https" };
        // Who trusts this very certificate gets an answer, so the server works.
        let trusting = Client::with_roots(RootCerts::from(vec![trusted]));
        assert_eq!(
            trusting.ask(false, &of("localhost")).map(|a| a.status).map_err(|e| e.to_string()),
            Ok(200)
        );
        // The same certificate for another name is refused, and so is it by the client that ships.
        assert_eq!(trusting.ask(false, &of("127.0.0.1")).err().unwrap().name(), "certificate");
        assert_eq!(Client::new().ask(false, &of("localhost")).err().unwrap().name(), "certificate");
        let _ = std::fs::remove_dir_all(&folder);
    }
}
