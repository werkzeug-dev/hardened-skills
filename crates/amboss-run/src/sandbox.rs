// SPDX-License-Identifier: AGPL-3.0-or-later
//! macOS Seatbelt profile for the skill's agent process and everything it starts.
//!
//! Reads: denied everywhere except the system, the toolchain, the run directory (clone, skill,
//! private caches) and what the grants name; forbidden targets stay hidden even there. Metadata
//! (`stat`) is allowed everywhere so tools can resolve paths; contents and listings are not.
//! Writes: the run directory, the skill's state, `/dev`; never read-only targets in the clone.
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

/// Keychain services: closed unless the agent signs in through the keychain.
const KEYCHAIN: &[&str] = &[
    "com.apple.SecurityServer",
    "com.apple.securityd",
    "com.apple.securityd.xpc",
];

/// What the agent itself needs, as the harness integration knows it: its state and
/// configuration folders, which of them it may not change, and whether it signs in through the
/// login keychain.
#[derive(Debug, Clone, Default)]
pub struct AgentAccess {
    /// Readable (the agent's binary and installation, configuration it only reads).
    pub read: Vec<PathBuf>,
    /// Readable and writable (its state folder). Forbidden targets inside stay reachable: the
    /// caller vouches for these paths.
    pub write: Vec<PathBuf>,
    /// Readable, never writable, even inside `write` (settings, hooks, instructions that steer
    /// later sessions).
    pub protect: Vec<PathBuf>,
    /// Neither readable nor writable, even inside `write` (other sessions' transcripts).
    pub hide: Vec<PathBuf>,
    /// The login keychain stays open (its files and services) for the agent's sign-in.
    pub keychain: bool,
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
    pub agent: AgentAccess,
    /// Files in the run directory nothing in the sandbox may change (the gate's configuration).
    pub fixed: Vec<PathBuf>,
    pub proxy_port: u16,
    /// Granted `localhost:<port>`s, reached directly.
    pub localhost: Vec<u16>,
}

#[must_use]
#[allow(clippy::too_many_lines)] // one linear sequence; splitting it hides the order
pub fn profile(spec: &Spec) -> String {
    let home = &spec.home;
    let agent = &spec.agent;
    let mut p = String::from("(version 1)\n(allow default)\n");

    // Reads. dyld reads the root directory itself at startup; without it every process aborts.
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
    p.push_str(")\n");

    // Forbidden targets stay hidden under the home directory and in the clone, even inside
    // granted paths. VCS internals in the clone are git's, reached through `git` capabilities.
    // Read-only targets inside hidden ones (`.claude/skills` in `.claude`) stay readable in the
    // clone, never writable (below); hidden targets inside them stay hidden, so the clone's
    // other hidden entries are denied after that carve-out (later rules win).
    let ws = re(&spec.workspace);
    let read_only: Vec<String> = policy::read_only_entries()
        .iter()
        .map(|e| format!("^{ws}/(.*/)?{}", entry_re(e)))
        .collect();
    let in_clone = || {
        policy::forbidden_entries()
            .filter(|(e, home_only)| !home_only && !is_vcs(e))
            .map(|(e, _)| e)
    };
    p.push_str("(deny file-read* file-write*");
    for (entry, home_only) in policy::forbidden_entries() {
        let anywhere = if home_only { "" } else { "(.*/)?" };
        let _ = write!(
            p,
            " (regex #\"^{}/{anywhere}{}(/|$)\")",
            re(home),
            entry_re(entry)
        );
    }
    for entry in in_clone().filter(|e| policy::holds_read_only(e)) {
        let _ = write!(p, " (regex #\"^{ws}/(.*/)?{}(/|$)\")", entry_re(entry));
    }
    p.push_str(")\n(allow file-read*");
    for r in &read_only {
        let _ = write!(p, " (regex #\"{r}(/|$)\")");
    }
    p.push_str(")\n(deny file-read* file-write*");
    for entry in in_clone() {
        if policy::holds_read_only(entry) {
            for r in &read_only {
                let _ = write!(p, " (regex #\"{r}/(.*/)?{}(/|$)\")", entry_re(entry));
            }
        } else {
            let _ = write!(p, " (regex #\"^{ws}/(.*/)?{}(/|$)\")", entry_re(entry));
        }
    }
    p.push_str(")\n");

    // The agent's own folders, which may be forbidden targets for the skill (agent state,
    // the keychain for its login).
    let agent_read: Vec<&PathBuf> = agent
        .read
        .iter()
        .chain(&agent.write)
        .chain(&agent.protect)
        .collect();
    if !agent_read.is_empty() || agent.keychain {
        p.push_str("(allow file-read*");
        for dir in agent_read {
            sub(&mut p, dir);
        }
        if agent.keychain {
            // The keychain client opens its files itself.
            sub(&mut p, &home.join("Library/Keychains"));
            lit(
                &mut p,
                &home.join("Library/Preferences/com.apple.security.plist"),
            );
        }
        p.push_str(")\n");
    }

    // Writes.
    p.push_str("(deny file-write*)\n(allow file-write*");
    for dir in [&spec.workspace, &spec.run_dir] {
        sub(&mut p, dir);
    }
    for dir in spec.write.iter().chain(&agent.write) {
        sub(&mut p, dir);
    }
    p.push_str(" (regex #\"^/dev/\"))\n");
    // Nothing may change what steers the agent later, the gate's configuration, or the clone's
    // git configuration and hooks (they run later outside the sandbox).
    p.push_str("(deny file-write*");
    for path in agent.protect.iter().chain(&spec.fixed) {
        sub(&mut p, path);
    }
    lit(&mut p, &spec.workspace.join(".git/config"));
    sub(&mut p, &spec.workspace.join(".git/hooks"));
    for r in &read_only {
        let _ = write!(p, " (regex #\"{r}(/|$)\")");
    }
    p.push_str(")\n");
    if !agent.hide.is_empty() {
        p.push_str("(deny file-read* file-write*");
        for path in &agent.hide {
            sub(&mut p, path);
        }
        p.push_str(")\n");
    }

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
        .chain(if agent.keychain { &[][..] } else { KEYCHAIN })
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

    fn spec(agent: AgentAccess) -> Spec {
        Spec {
            home: "/Users/a.b".into(),
            workspace: "/tmp/run/ws".into(),
            run_dir: "/tmp/run".into(),
            read: vec!["/Users/a.b/.cargo".into()],
            write: vec!["/Users/a.b/.local/state/amboss/skills/x".into()],
            agent,
            fixed: vec!["/tmp/run/gate.json".into()],
            proxy_port: 4242,
            localhost: vec![3000],
        }
    }

    #[test]
    fn builds_profile_without_agent_state() {
        let p = profile(&spec(AgentAccess::default()));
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
        assert!(p.contains(r#"(subpath "/tmp/run/gate.json")"#));
        assert!(p.contains(r#"(remote ip "localhost:4242")"#));
        assert!(p.contains(r#"(remote ip "localhost:3000")"#));
        assert!(p.contains(r#"(global-name "com.apple.SecurityServer")"#));
        assert!(p.contains(r#"(global-name "com.apple.coreservices.launchservicesd")"#));
        assert!(!p.contains("Keychains\")"));
    }

    #[test]
    fn read_only_targets_are_readable_not_writable_and_keep_hidden_ones_hidden() {
        let p = profile(&spec(AgentAccess::default()));
        let skills = r"^/tmp/run/ws/(.*/)?\.[cC][lL][aA][uU][dD][eE]/[sS][kK][iI][lL][lL][sS]";
        let claude = r#"^/tmp/run/ws/(.*/)?\.[cC][lL][aA][uU][dD][eE](/|$)")"#;
        let env = r#"^/tmp/run/ws/(.*/)?\.[eE][nN][vV][^/]*(/|$)")"#;
        let allow = p.find(&format!("(regex #\"{skills}(/|$)\")")).unwrap();
        assert!(p[..allow].contains(claude), "`.claude` is hidden first");
        let rehide = &p[allow..p[allow..].find("(deny file-write*)").unwrap() + allow];
        assert!(rehide.contains(env), "later rules win in Seatbelt");
        assert!(rehide.contains(&format!("{skills}/(.*/)?\\.[cC][lL][aA][uU][dD][eE](/|$)")));
        assert!(!rehide.contains(claude), "`.claude/skills` stays readable");
        let write = p.find("(allow file-write*").unwrap();
        let deny = p[write..].find("(deny file-write*").unwrap() + write;
        assert!(p[deny..].lines().next().unwrap().contains(skills));
    }

    #[test]
    fn agent_state_is_carved_back_after_forbidden_targets() {
        let p = profile(&spec(AgentAccess {
            write: vec!["/Users/a.b/.agent".into()],
            protect: vec!["/Users/a.b/.agent/settings.json".into()],
            hide: vec!["/Users/a.b/.agent/sessions".into()],
            keychain: true,
            ..AgentAccess::default()
        }));
        let forbidden = p.find("(regex #\"^/Users/a\\.b/").unwrap();
        let allow = p
            .find(r#"(allow file-read* (subpath "/Users/a.b/.agent")"#)
            .unwrap();
        assert!(allow > forbidden, "later rules win in Seatbelt");
        assert!(p.contains(r#"(subpath "/Users/a.b/Library/Keychains")"#));
        assert!(!p.contains("com.apple.SecurityServer"));
        let protect = p.find(r#"(deny file-write* (subpath "/Users/a.b/.agent/settings.json")"#);
        let write = p
            .find(r#"(allow file-write* (subpath "/tmp/run/ws")"#)
            .unwrap();
        assert!(protect.unwrap() > write);
        assert!(
            p.contains(r#"(deny file-read* file-write* (subpath "/Users/a.b/.agent/sessions"))"#)
        );
    }
}
