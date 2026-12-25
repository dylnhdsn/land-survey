//! robots.txt after RFC 9309, stricter in one point: a bar that names AI agents binds us too.

/// Agents of AI services. Whoever bars one of them by name bars us.
const AI_AGENTS: [&str; 14] = [
    "anthropic-ai",
    "claudebot",
    "claude-web",
    "claude-user",
    "claude-searchbot",
    "gptbot",
    "chatgpt-user",
    "oai-searchbot",
    "ccbot",
    "google-extended",
    "perplexitybot",
    "bytespider",
    "cohere-ai",
    "ai2bot",
];
/// Our own name in a robots.txt.
const OURS: &str = "landsurvey";

#[derive(Debug, Default)]
struct Group {
    agents: Vec<String>,
    /// Whether it allows, and the pattern.
    rules: Vec<(bool, String)>,
}

/// The rules of one server.
#[derive(Debug, Default)]
pub(crate) struct Robots {
    groups: Vec<Group>,
    /// The longest pause that a group for us asks for, in seconds.
    pub(crate) delay: u64,
}

impl Robots {
    pub(crate) fn read(text: &str) -> Self {
        let mut robots = Self::default();
        let mut in_agents = false;
        for line in text.trim_start_matches('\u{feff}').lines() {
            let line = line.split('#').next().unwrap_or("");
            let Some((key, value)) = line.split_once(':') else { continue };
            let (key, value) = (key.trim().to_ascii_lowercase(), value.trim());
            if key == "user-agent" {
                if !in_agents {
                    robots.groups.push(Group::default());
                }
                in_agents = true;
                if let Some(group) = robots.groups.last_mut() {
                    group.agents.push(value.to_ascii_lowercase());
                }
                continue;
            }
            let Some(group) = robots.groups.last_mut() else { continue };
            match key.as_str() {
                "allow" | "disallow" => {
                    in_agents = false;
                    if !value.is_empty() {
                        group.rules.push((key == "allow", plain(value)));
                    }
                }
                "crawl-delay" => {
                    in_agents = false;
                    if group.agents.iter().any(|agent| agent == "*" || agent == OURS)
                        && let Ok(seconds) = value.parse::<f64>()
                    {
                        // A negative or huge number saturates.
                        robots.delay = robots.delay.max(seconds.ceil() as u64);
                    }
                }
                _ => {}
            }
        }
        robots
    }

    /// Whether we may ask for a path with its query. All of these must agree: the groups that name
    /// us (without one, those for `*`), and the groups of every AI agent.
    pub(crate) fn allows(&self, path: &str) -> bool {
        let path = plain(path);
        let named = |name: &str| self.groups.iter().any(|group| group.agents.iter().any(|a| a == name));
        let ours = if named(OURS) { OURS } else { "*" };
        std::iter::once(ours).chain(AI_AGENTS).all(|agent| {
            let rules =
                self.groups.iter().filter(|g| g.agents.iter().any(|a| a == agent)).flat_map(|g| &g.rules);
            // The longest pattern decides; between equals the one that allows.
            rules
                .filter(|(_, pattern)| matches(pattern, &path))
                .max_by_key(|(allow, pattern)| (pattern.len(), *allow))
                .is_none_or(|(allow, _)| *allow)
        })
    }
}

/// One spelling for a path: `%41` becomes `A`. An escaped `/`, `*`, `$` or `%` stays as it is.
fn plain(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut text = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        let code = (byte == b'%')
            .then(|| path.get(at + 1..at + 3).and_then(|digits| u8::from_str_radix(digits, 16).ok()))
            .flatten();
        match code {
            Some(code) if code.is_ascii_graphic() && !b"/*$%".contains(&code) => {
                text.push(code);
                at += 3;
            }
            Some(_) => {
                text.extend(path.get(at..at + 3).unwrap_or("").to_ascii_uppercase().bytes());
                at += 3;
            }
            None => {
                text.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&text).into_owned()
}

/// Whether a pattern with `*` and a last `$` fits the start of a path.
fn matches(pattern: &str, path: &str) -> bool {
    let (pattern, to_the_end) = pattern.strip_suffix('$').map_or((pattern, false), |p| (p, true));
    let mut pieces = pattern.split('*');
    let Some(mut rest) = path.strip_prefix(pieces.next().unwrap_or("")) else { return false };
    let mut last = None;
    for piece in pieces {
        let Some(at) = rest.find(piece) else { return false };
        rest = rest.get(at + piece.len()..).unwrap_or("");
        last = Some(piece);
    }
    !to_the_end || rest.is_empty() || last.is_some_and(|piece| rest.ends_with(piece))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longest_rule_decides() {
        let robots = Robots::read(
            "User-agent: a\nUser-agent: *\nDisallow: /private\nAllow: /private/open # why\nDisallow: /*.zip$\nCrawl-delay: 20",
        );
        for (path, allowed) in [
            ("/", true),
            ("/private/x", false),
            ("/private/open/x", true),
            ("/%70rivate/x", false),
            ("/a/b.zip", false),
            ("/a/b.zip?x", true),
            ("/a.zip/b.zip", false),
        ] {
            assert_eq!(robots.allows(path), allowed, "{path}");
        }
        assert_eq!(robots.delay, 20);
        assert!(Robots::read("").allows("/x"));
        assert!(Robots::read("User-agent: *\nDisallow:").allows("/x"));
    }

    #[test]
    fn a_bar_for_ai_agents_or_for_us_binds() {
        for agent in ["ClaudeBot", "anthropic-ai", "GPTBot", "landsurvey"] {
            let robots =
                Robots::read(&format!("User-agent: *\nAllow: /\n\nUser-agent: {agent}\nDisallow: /data"));
            assert!(!robots.allows("/data/x"), "{agent}");
            assert!(robots.allows("/other"), "{agent}");
        }
        assert!(Robots::read("User-agent: examplebot\nDisallow: /").allows("/x"));
    }
}
