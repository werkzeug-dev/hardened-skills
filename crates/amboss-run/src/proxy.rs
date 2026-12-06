// SPDX-License-Identifier: AGPL-3.0-or-later
//! Egress allowlist: a local HTTP proxy the sandbox may talk to, and nothing else.
//! HTTPS goes through `CONNECT host:port`; plain HTTP through absolute-form requests.
//! Names are resolved here, and connections to loopback, private, link-local and multicast
//! addresses are refused (DNS rebinding, cloud metadata endpoints).

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use anyhow::Result;

/// A running proxy. Dropping it stops accepting connections; open ones end on their own.
#[derive(Debug)]
pub struct Proxy {
    pub port: u16,
    blocked: Arc<Mutex<BTreeMap<String, usize>>>,
    stop: Arc<AtomicBool>,
}

impl Drop for Proxy {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Wake the accept loop so it sees the flag.
        let _ = TcpStream::connect(("127.0.0.1", self.port));
    }
}

impl Proxy {
    /// Hosts the skill tried to reach but may not, with how often.
    #[must_use]
    pub fn blocked(&self) -> BTreeMap<String, usize> {
        self.blocked.lock().expect("proxy lock").clone()
    }
}

/// Start the proxy on a free localhost port. `allowed` are hostnames (port 443) or `host:port`.
pub fn start(allowed: Vec<String>) -> Result<Proxy> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let blocked = Arc::new(Mutex::new(BTreeMap::new()));
    let (allowed, log) = (Arc::new(allowed), blocked.clone());
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    thread::spawn(move || {
        for client in listener.incoming().flatten() {
            if stopped.load(Ordering::SeqCst) {
                return;
            }
            let (allowed, log) = (allowed.clone(), log.clone());
            thread::spawn(move || {
                let _ = handle(client, &allowed, &log);
            });
        }
    });
    Ok(Proxy {
        port,
        blocked,
        stop,
    })
}

fn handle(
    client: TcpStream,
    allowed: &[String],
    blocked: &Mutex<BTreeMap<String, usize>>,
) -> io::Result<()> {
    let mut reader = BufReader::new(client.try_clone()?);
    let mut head = Vec::new();
    loop {
        let n = reader.read_until(b'\n', &mut head)?;
        if n == 0 || head.ends_with(b"\r\n\r\n") || head.len() > 64 * 1024 {
            break;
        }
    }
    let text = String::from_utf8_lossy(&head);
    let mut words = text.split_whitespace();
    let (method, target) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    let authority = if method == "CONNECT" {
        target.to_string()
    } else {
        let rest = target.strip_prefix("http://").unwrap_or("");
        let host = rest.split('/').next().unwrap_or("");
        if host.contains(':') {
            host.to_string()
        } else {
            format!("{host}:80")
        }
    };
    let (host, port) = authority
        .rsplit_once(':')
        .map_or((authority.as_str(), 0), |(h, p)| {
            (h, p.parse().unwrap_or(0))
        });
    let host = host.to_lowercase();
    let mut client = client;
    let target = permits(allowed, &host, port, || {
        (host.as_str(), port)
            .to_socket_addrs()
            .map(Iterator::collect)
    });
    let Some(addr) = target else {
        *blocked
            .lock()
            .expect("proxy lock")
            .entry(format!("{host}:{port}"))
            .or_default() += 1;
        client.write_all(
            b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        )?;
        return Ok(());
    };
    let Ok(mut upstream) = TcpStream::connect(addr) else {
        client.write_all(
            b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        )?;
        return Ok(());
    };
    if method == "CONNECT" {
        client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
    } else {
        upstream.write_all(&head)?;
    }
    // Bytes the client sent after the head (rare before the 200, but possible).
    upstream.write_all(reader.buffer())?;
    pipe(reader.into_inner(), upstream)
}

/// The address to connect to, if `host:port` is granted and resolves only to public addresses.
pub fn permits(
    allowed: &[String],
    host: &str,
    port: u16,
    resolve: impl FnOnce() -> io::Result<Vec<SocketAddr>>,
) -> Option<SocketAddr> {
    if host.is_empty() || !crate::gate::host_allowed(allowed, host, port) {
        return None;
    }
    let addrs = resolve().ok()?;
    if addrs.is_empty() || addrs.iter().any(|a| !public(a.ip())) {
        return None;
    }
    addrs.first().copied()
}

/// Not loopback, private, link-local, shared, multicast, documentation or unspecified.
fn public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            !(v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_multicast()
                || v4.is_broadcast()
                || v4.is_unspecified()
                || v4.is_documentation()
                || a == 0
                || (a == 100 && (64..128).contains(&b)))
        }
        IpAddr::V6(v6) => {
            let first = v6.segments()[0];
            if let Some(v4) = v6.to_ipv4_mapped() {
                return public(IpAddr::V4(v4));
            }
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (first & 0xfe00) == 0xfc00
                || (first & 0xffc0) == 0xfe80)
        }
    }
}

fn pipe(client: TcpStream, upstream: TcpStream) -> io::Result<()> {
    let (mut c_read, mut u_write) = (client.try_clone()?, upstream.try_clone()?);
    let up = thread::spawn(move || {
        let _ = copy(&mut c_read, &mut u_write);
        let _ = u_write.shutdown(Shutdown::Write);
    });
    let (mut u_read, mut c_write) = (upstream, client);
    let _ = copy(&mut u_read, &mut c_write);
    let _ = c_write.shutdown(Shutdown::Write);
    let _ = up.join();
    Ok(())
}

fn copy(from: &mut impl Read, to: &mut impl Write) -> io::Result<u64> {
    io::copy(from, to)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(port: u16, line: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(format!("{line}\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut out = String::new();
        let _ = s.read_to_string(&mut out);
        out
    }

    #[test]
    fn blocks_by_host_port_and_address() {
        let allowed = vec!["docs.rs".to_string(), "example.com:8443".to_string()];
        let public = || Ok(vec!["93.184.215.14:443".parse().unwrap()]);
        assert!(permits(&allowed, "docs.rs", 443, public).is_some());
        assert!(permits(&allowed, "docs.rs", 80, public).is_none());
        assert!(permits(&allowed, "evil.example", 443, public).is_none());
        let rebinding = || Ok(vec!["127.0.0.1:443".parse().unwrap()]);
        assert!(permits(&allowed, "docs.rs", 443, rebinding).is_none());
        let metadata = || Ok(vec!["169.254.169.254:8443".parse().unwrap()]);
        assert!(permits(&allowed, "example.com", 8443, metadata).is_none());

        let proxy = start(allowed).unwrap();
        let denied = request(proxy.port, "CONNECT evil.example:443 HTTP/1.1");
        assert!(denied.starts_with("HTTP/1.1 403"), "{denied}");
        assert_eq!(proxy.blocked().get("evil.example:443"), Some(&1));
    }
}
