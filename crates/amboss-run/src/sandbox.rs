// SPDX-License-Identifier: AGPL-3.0-or-later
//! macOS Seatbelt profile for the skill's agent process and everything it starts.
//!
//! Reads: denied everywhere except the system, the toolchain, the run directory (clone, skill,
//! private caches) and what the grants name; forbidden targets stay hidden even there. Metadata
//! (`stat`) is allowed everywhere so tools can resolve paths; contents and listings are not.
//! Writes: the run directory, the skill's state, `/dev`.
//! Network: only the egress proxy, granted `localhost:<port>`s and sockets in the run directory.
//! Escapes: Launch Services, Apple Events and DNS lookups are unreachable.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use amboss_core::policy;

/// System locations every process needs: libraries, binaries, toolchains installed system-wide.
const SYSTEM: &[&str] = &[
    "/System",
    "/usr",
    "/bin",
    "/sbin",
    "/Library",
    "/Applications",
    "/opt",
    "/nix",
    "/private/etc",
    "/private/var/db/timezone",
    "/private/var/select",
    "/private/var/run",
    "/dev",
];

/// Mach services that start programs outside the sandbox or resolve names behind the proxy.
const ESCAPES: &[&str] = &[
    "com.apple.coreservices.launchservicesd",
    "com.apple.coreservices.appleevents",
    "com.apple.lsd.mapdb",
    "com.apple.lsd.modifydb",
    "com.apple.dnssd.service",
    "com.apple.mDNSResponder",
];

/// Keychain services: closed when the agent authenticates without the keychain.
const KEYCHAIN: &[&str] = &[
    "com.apple.SecurityServer",
    "com.apple.securityd",
    "com.apple.securityd.xpc",
];

/// Where the agent keeps its own state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentState {
    /// A directory in the run (`CLAUDE_CONFIG_DIR`); the keychain stays closed.
    Private(PathBuf),
    /// The user's `~/.claude` and `~/.claude.json`, with the keychain open for the login.
    Shared,
}

/// Everything the profile is built from. All paths must be canonical (Seatbelt sees real paths).
#[derive(Debug)]
pub struct Spec {
    pub home: PathBuf,
    pub workspace: PathBuf,
    pub run_dir: PathBuf,
    /// Readable besides the system and the run directory (toolchain, read grants).
    pub read: Vec<PathBuf>,
    /// Writable besides the run directory (`$SKILL_STATE`).
    pub write: Vec<PathBuf>,
    pub agent: AgentState,
    pub proxy_port: u16,
    /// Granted `localhost:<port>`s, reached directly.
    pub localhost: Vec<u16>,
}

/// Agent state inside `~/.claude` the agent may not change: what steers future agents.
const PROTECTED_AGENT_CONFIG: &str = r"/\.claude/(settings[^/]*\.json|CLAUDE\.md|hooks|skills|agents|commands|plugins|output-styles|keybindings\.json|rules)(/|$)";

#[must_use]
#[allow(clippy::too_many_lines)] // one linear sequence; splitting it hides the order
pub fn profile(spec: &Spec) -> String {
    let home = &spec.home;
    let claude_dir = home.join(".claude");
    let claude_json = home.join(".claude.json");
    let shared = spec.agent == AgentState::Shared;
    let mut p = String::from("(version 1)\n(allow default)\n");

    // Reads.
    // dyld reads the root directory itself at startup; without it every process aborts.
    p.push_str("(deny file-read*)\n(allow file-read-metadata)\n(allow file-read* (literal \"/\")");
    for dir in SYSTEM {
        sub(&mut p, Path::new(dir));
    }
    for dir in [&spec.workspace, &spec.run_dir] {
        sub(&mut p, dir);
    }
    for dir in spec.read.iter().chain(&spec.write) {
        sub(&mut p, dir);
    }
    if shared {
        sub(&mut p, &claude_dir);
        lit(&mut p, &claude_json);
        // The agent's login is in the keychain; the keychain client opens its files itself.
        sub(&mut p, &home.join("Library/Keychains"));
        lit(
            &mut p,
            &home.join("Library/Preferences/com.apple.security.plist"),
        );
    }
    p.push_str(")\n");

    // Forbidden targets stay hidden under the home directory and in the clone, even inside
    // granted paths. VCS internals in the clone are git's, reached through `git` capabilities.
    p.push_str("(deny file-read* file-write*");
    for (entry, home_only) in policy::forbidden_entries() {
        let keep_for_agent = shared
            && (entry.eq_ignore_ascii_case(".claude")
                || entry.eq_ignore_ascii_case(".claude.json")
                || entry.eq_ignore_ascii_case("Library/Keychains"));
        if !keep_for_agent {
            let anywhere = if home_only { "" } else { "(.*/)?" };
            let _ = write!(
                p,
                " (regex #\"^{}/{anywhere}{}(/|$)\")",
                re(home),
                entry_re(entry)
            );
        }
        if !home_only && !is_vcs(entry) {
            let _ = write!(
                p,
                " (regex #\"^{}/(.*/)?{}(/|$)\")",
                re(&spec.workspace),
                entry_re(entry)
            );
        }
    }
    p.push_str(")\n");

    // Writes.
    p.push_str("(deny file-write*)\n(allow file-write*");
    for dir in [&spec.workspace, &spec.run_dir] {
        sub(&mut p, dir);
    }
    for dir in &spec.write {
        sub(&mut p, dir);
    }
    if shared {
        sub(&mut p, &claude_dir);
        lit(&mut p, &claude_json);
        let _ = write!(p, " (regex #\"^{}\\.\")", re(&claude_json));
    }
    p.push_str(" (regex #\"^/dev/\"))\n");
    if shared {
        let _ = writeln!(
            p,
            "(deny file-write* (regex #\"^{}{PROTECTED_AGENT_CONFIG}\"))",
            re(home)
        );
        // Other sessions' transcripts and prompt history stay private.
        p.push_str("(deny file-read* file-write*");
        sub(&mut p, &claude_dir.join("projects"));
        lit(&mut p, &claude_dir.join("history.jsonl"));
        p.push_str(")\n");
    }
    // The clone's git configuration and hooks run later outside the sandbox if they could change.
    p.push_str("(deny file-write*");
    lit(&mut p, &spec.workspace.join(".git/config"));
    sub(&mut p, &spec.workspace.join(".git/hooks"));
    p.push_str(")\n");

    // Network: unix sockets only inside the run directory (docker, ssh-agent and other agents'
    // sockets are doors out of the sandbox), the proxy, granted local ports.
    p.push_str("(deny network*)\n(allow network* (remote unix-socket");
    sub(&mut p, &spec.run_dir);
    p.push_str("))\n");
    let _ = writeln!(
        p,
        "(allow network-outbound (remote ip \"localhost:{}\"))",
        spec.proxy_port
    );
    for port in &spec.localhost {
        let _ = writeln!(
            p,
            "(allow network* (remote ip \"localhost:{port}\"))\n(allow network* (local ip \"localhost:{port}\"))"
        );
    }

    p.push_str("(deny mach-lookup");
    for name in ESCAPES
        .iter()
        .chain(if shared { &[][..] } else { KEYCHAIN })
    {
        let _ = write!(p, " (global-name \"{name}\")");
    }
    p.push_str(")\n");
    p
}

fn is_vcs(entry: &str) -> bool {
    [".git", ".jj", ".hg", ".svn"].contains(&entry)
}

fn sub(p: &mut String, path: &Path) {
    let _ = write!(p, " (subpath {})", quote(path));
}

fn lit(p: &mut String, path: &Path) {
    let _ = write!(p, " (literal {})", quote(path));
}

fn quote(path: &Path) -> String {
    format!(
        "\"{}\"",
        path.to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
    )
}

fn re(path: &Path) -> String {
    escape(&path.to_string_lossy())
}

fn escape(s: &str) -> String {
    s.chars().fold(String::new(), |mut out, c| {
        if r#"\^$.|?*+()[]{}""#.contains(c) {
            out.push('\\');
        }
        out.push(c);
        out
    })
}

/// A forbidden-target entry as a case-insensitive regex; `*` stays within one segment.
fn entry_re(entry: &str) -> String {
    entry.chars().fold(String::new(), |mut out, c| {
        match c {
            '*' => out.push_str("[^/]*"),
            c if c.is_ascii_alphabetic() => {
                let _ = write!(
                    out,
                    "[{}{}]",
                    c.to_ascii_lowercase(),
                    c.to_ascii_uppercase()
                );
            }
            c => out.push_str(&escape(&c.to_string())),
        }
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(agent: AgentState) -> Spec {
        Spec {
            home: "/Users/a.b".into(),
            workspace: "/tmp/run/ws".into(),
            run_dir: "/tmp/run".into(),
            read: vec!["/Users/a.b/.cargo".into()],
            write: vec!["/Users/a.b/.local/state/amboss/skills/x".into()],
            agent,
            proxy_port: 4242,
            localhost: vec![3000],
        }
    }

    #[test]
    fn builds_private_profile() {
        let p = profile(&spec(AgentState::Private("/tmp/run/agent".into())));
        assert!(p.contains("(deny file-read*)\n(allow file-read-metadata)"));
        assert!(p.contains(r#"(subpath "/Users/a.b/.cargo")"#));
        assert!(p.contains(r#"(regex #"^/Users/a\.b/(.*/)?\.[sS][sS][hH](/|$)")"#));
        assert!(p.contains(r#"(regex #"^/Users/a\.b/\.[zZ][sS][hH][rR][cC](/|$)")"#));
        assert!(p.contains(r#"(regex #"^/tmp/run/ws/(.*/)?\.[eE][nN][vV][^/]*(/|$)")"#));
        assert!(
            !p.contains(r"ws/(.*/)?\.[gG][iI][tT](/|$)"),
            "git keeps its directory"
        );
        assert!(p.contains(r#"(literal "/tmp/run/ws/.git/config")"#));
        assert!(p.contains(r#"(remote ip "localhost:4242")"#));
        assert!(p.contains(r#"(remote ip "localhost:3000")"#));
        assert!(p.contains(r#"(global-name "com.apple.SecurityServer")"#));
        assert!(p.contains(r#"(global-name "com.apple.coreservices.launchservicesd")"#));
        assert!(!p.contains("Keychains\")"));
    }

    #[test]
    fn shared_agent_state_keeps_login() {
        let p = profile(&spec(AgentState::Shared));
        assert!(p.contains(r#"(subpath "/Users/a.b/Library/Keychains")"#));
        assert!(!p.contains("com.apple.SecurityServer"));
        assert!(p.contains(r#"(deny file-write* (regex #"^/Users/a\.b/\.claude/(settings"#));
    }
}
