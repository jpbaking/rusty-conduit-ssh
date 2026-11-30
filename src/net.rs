//! Upstream dial utilities for the SSH tunnel.
//!
//! The socket helpers ([`KeepaliveSettings`], [`PrefixedStream`], [`relay_bidirectional`],
//! ...) and the [`UpstreamDialer`] contract come from `rusty-conduit-engine` and are
//! re-exported here. This module adds what is specific to rusty-conduit-ssh: the live
//! [`TunnelState`] published by the SSH supervisor and [`Socks5UpstreamDialer`], which speaks
//! RFC 1928 to the local `ssh -D` listener and sends hostnames as `ATYP=0x03`, so DNS is
//! resolved on the SSH target and never locally. While the supervisor is reconnecting, a dial
//! waits for the tunnel within its connect timeout; once the supervisor has stopped, it fails
//! at once. The forward proxy registers it as an
//! API-only `external` engine profile; the reverse proxy (`ssh -R`) egresses through the
//! engine's [`DirectDialer`].

use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::TcpStream;
use tokio::sync::watch;
use tokio::time::Instant;

pub use rusty_conduit_engine::net::*;
use rusty_conduit_engine::upstream::socks5;
pub use rusty_conduit_engine::upstream::{
    DialError, DialFuture, DirectDialer, UpstreamDialer, UpstreamStream,
};

/// Live state of the SSH dynamic tunnel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TunnelState {
    /// `ssh` is starting and its SOCKS listener is not yet usable.
    Connecting,
    /// The SOCKS listener at this address is accepting connections.
    Ready(SocketAddr),
    /// The tunnel is down, for the given reason.
    Disconnected(String),
}

/// Dials targets through the SOCKS5 listener published by the SSH supervisor.
///
/// A dial made while the tunnel is down waits for it to become ready again, and the wait
/// counts against the dial's connect timeout. It fails at once when the supervisor has
/// stopped (`--no-reconnect` after a drop, or shutdown), because the tunnel cannot return.
#[derive(Debug, Clone)]
pub struct Socks5UpstreamDialer {
    state: watch::Receiver<TunnelState>,
}

impl Socks5UpstreamDialer {
    /// Create a dialer that follows the given tunnel state.
    pub fn new(state: watch::Receiver<TunnelState>) -> Self {
        Self { state }
    }

    /// The SOCKS address once the tunnel is ready, waiting until `deadline` at most.
    async fn ready_addr(&self, deadline: Instant) -> io::Result<SocketAddr> {
        let mut state = self.state.clone();
        let ready = match tokio::time::timeout_at(
            deadline,
            state.wait_for(|s| matches!(s, TunnelState::Ready(_))),
        )
        .await
        {
            Ok(Ok(current)) => match *current {
                TunnelState::Ready(addr) => Some(addr),
                _ => None,
            },
            _ => None,
        };
        if let Some(addr) = ready {
            return Ok(addr);
        }
        let message = match &*state.borrow() {
            TunnelState::Ready(addr) => return Ok(*addr),
            TunnelState::Connecting => "SSH tunnel is still connecting".to_string(),
            TunnelState::Disconnected(reason) => format!("SSH tunnel is disconnected: {reason}"),
        };
        Err(not_connected(message))
    }
}

impl UpstreamDialer for Socks5UpstreamDialer {
    fn connect(&self, host: &str, port: u16, timeout: Duration) -> DialFuture<'_> {
        let host = host.to_owned();
        Box::pin(async move {
            let deadline = Instant::now() + timeout;
            let request = socks5::encode_connect_request(&host, port)?;
            let proxy = self.ready_addr(deadline).await?;
            let stream = tokio::time::timeout_at(deadline, async {
                let mut stream = TcpStream::connect(proxy).await?;
                stream.set_nodelay(true)?;
                socks5::handshake(&mut stream, None, &request).await?;
                Ok::<_, io::Error>(stream)
            })
            .await
            .map_err(|_| timed_out(&host, port, timeout))??;
            Ok(UpstreamStream::Tcp(stream))
        })
    }

    fn redacted_upstream(&self) -> String {
        match &*self.state.borrow() {
            TunnelState::Ready(addr) => format!("socks5://{addr}"),
            TunnelState::Connecting | TunnelState::Disconnected(_) => "ssh-tunnel".to_string(),
        }
    }
}

/// The tunnel is not usable: typed [`DialError::NotConnected`] carried with
/// [`io::ErrorKind::NotConnected`] (HTTP `502`, SOCKS general failure).
fn not_connected(message: String) -> io::Error {
    DialError::NotConnected {
        kind: io::ErrorKind::NotConnected,
        message,
    }
    .into_io()
}

/// Typed [`DialError::Timeout`] (kind [`io::ErrorKind::TimedOut`], HTTP `504`).
fn timed_out(host: &str, port: u16, timeout: Duration) -> io::Error {
    DialError::Timeout {
        message: format!(
            "connect to {host}:{port} timed out after {}",
            humantime::format_duration(timeout)
        ),
    }
    .into_io()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusty_conduit_engine::upstream::socks5::encode_connect_request;
    use std::net::Ipv6Addr;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio::task::JoinHandle;

    const T: Duration = Duration::from_secs(5);

    const ATYP_IPV4: u8 = 0x01;
    const ATYP_DOMAIN: u8 = 0x03;
    const ATYP_IPV6: u8 = 0x04;

    /// One-shot SOCKS5 server: returns the raw CONNECT request it received.
    async fn mock_socks(reply: Vec<u8>) -> (SocketAddr, JoinHandle<Vec<u8>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let task = tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut greeting = [0u8; 3];
            sock.read_exact(&mut greeting).await.unwrap();
            assert_eq!(greeting, [0x05, 0x01, 0x00]);
            sock.write_all(&[0x05, 0x00]).await.unwrap();

            let mut request = vec![0u8; 4];
            sock.read_exact(&mut request).await.unwrap();
            let rest = match request[3] {
                ATYP_IPV4 => 6,
                ATYP_IPV6 => 18,
                ATYP_DOMAIN => {
                    let len = sock.read_u8().await.unwrap();
                    request.push(len);
                    usize::from(len) + 2
                }
                other => panic!("bad atyp {other}"),
            };
            let start = request.len();
            request.resize(start + rest, 0);
            sock.read_exact(&mut request[start..]).await.unwrap();

            sock.write_all(&reply).await.unwrap();
            sock.write_all(b"hello").await.unwrap();
            sock.shutdown().await.unwrap();
            request
        });
        (addr, task)
    }

    fn dialer(addr: SocketAddr) -> (watch::Sender<TunnelState>, Socks5UpstreamDialer) {
        let (tx, rx) = watch::channel(TunnelState::Ready(addr));
        (tx, Socks5UpstreamDialer::new(rx))
    }

    fn ok_reply() -> Vec<u8> {
        vec![0x05, 0x00, 0x00, 0x01, 127, 0, 0, 1, 0x1f, 0x90]
    }

    async fn assert_payload(stream: UpstreamStream) {
        let UpstreamStream::Tcp(mut stream) = stream else {
            panic!("expected a TCP stream, got {stream:?}");
        };
        assert!(stream.nodelay().unwrap());
        let mut payload = Vec::new();
        stream.read_to_end(&mut payload).await.unwrap();
        assert_eq!(payload, b"hello");
    }

    #[tokio::test]
    async fn dials_ipv4_literal_with_atyp_1() {
        let (addr, server) = mock_socks(ok_reply()).await;
        let (_tx, d) = dialer(addr);
        assert_payload(d.connect("192.0.2.7", 443, T).await.unwrap()).await;
        assert_eq!(
            server.await.unwrap(),
            [5, 1, 0, 1, 192, 0, 2, 7, 0x01, 0xbb]
        );
    }

    #[tokio::test]
    async fn dials_ipv6_literal_with_atyp_4() {
        for host in ["2001:db8::1", "[2001:db8::1]"] {
            let (addr, server) = mock_socks(ok_reply()).await;
            let (_tx, d) = dialer(addr);
            assert_payload(d.connect(host, 80, T).await.unwrap()).await;
            let mut expected = vec![5, 1, 0, 4];
            expected.extend_from_slice(&"2001:db8::1".parse::<Ipv6Addr>().unwrap().octets());
            expected.extend_from_slice(&[0, 80]);
            assert_eq!(server.await.unwrap(), expected);
        }
    }

    #[tokio::test]
    async fn sends_hostname_as_atyp_3_for_remote_dns() {
        let (addr, server) = mock_socks(ok_reply()).await;
        let (_tx, d) = dialer(addr);
        // `.invalid` can never resolve locally, so success proves no local lookup happened.
        assert_payload(d.connect("target.invalid", 8080, T).await.unwrap()).await;
        let mut expected = vec![5, 1, 0, 3, 14];
        expected.extend_from_slice(b"target.invalid");
        expected.extend_from_slice(&8080u16.to_be_bytes());
        assert_eq!(server.await.unwrap(), expected);
    }

    #[tokio::test]
    async fn consumes_every_bound_address_form() {
        let mut domain = vec![0x05, 0x00, 0x00, 0x03, 4];
        domain.extend_from_slice(b"bind\x00\x50");
        let mut v6 = vec![0x05, 0x00, 0x00, 0x04];
        v6.extend_from_slice(&[0u8; 18]);
        for reply in [domain, v6] {
            let (addr, server) = mock_socks(reply).await;
            let (_tx, d) = dialer(addr);
            assert_payload(d.connect("example.test", 80, T).await.unwrap()).await;
            server.await.unwrap();
        }
    }

    #[tokio::test]
    async fn maps_reply_codes_to_error_kinds() {
        let cases = [
            (0x01, io::ErrorKind::Other),
            (0x02, io::ErrorKind::PermissionDenied),
            (0x03, io::ErrorKind::NetworkUnreachable),
            (0x04, io::ErrorKind::HostUnreachable),
            (0x05, io::ErrorKind::ConnectionRefused),
            (0x06, io::ErrorKind::TimedOut),
            (0x07, io::ErrorKind::Unsupported),
            (0x08, io::ErrorKind::Unsupported),
            (0x7f, io::ErrorKind::Other),
        ];
        for (code, kind) in cases {
            let (addr, server) = mock_socks(vec![0x05, code, 0x00, 0x01, 0, 0, 0, 0, 0, 0]).await;
            let (_tx, d) = dialer(addr);
            let err = d.connect("example.test", 80, T).await.unwrap_err();
            assert_eq!(err.kind(), kind, "reply 0x{code:02x}");
            server.await.unwrap();
        }
    }

    #[tokio::test]
    async fn rejects_refused_auth_method() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut greeting = [0u8; 3];
            sock.read_exact(&mut greeting).await.unwrap();
            sock.write_all(&[0x05, 0xff]).await.unwrap();
        });
        let (_tx, d) = dialer(addr);
        let err = d.connect("example.test", 80, T).await.unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
    }

    #[tokio::test]
    async fn times_out_on_silent_proxy() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (_tx, d) = dialer(addr);
        let err = d
            .connect("example.test", 80, Duration::from_millis(100))
            .await
            .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::TimedOut);
        drop(listener);
    }

    fn down_states() -> [TunnelState; 2] {
        [
            TunnelState::Connecting,
            TunnelState::Disconnected("ssh exited".into()),
        ]
    }

    #[tokio::test]
    async fn fails_at_once_when_the_supervisor_has_stopped() {
        for state in down_states() {
            let (tx, rx) = watch::channel(state);
            drop(tx);
            let d = Socks5UpstreamDialer::new(rx);
            let started = Instant::now();
            let err = d.connect("example.test", 80, T).await.unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::NotConnected);
            assert!(started.elapsed() < Duration::from_secs(1), "{err}");
        }
    }

    #[tokio::test]
    async fn waits_for_a_reconnecting_tunnel() {
        for state in down_states() {
            let (addr, server) = mock_socks(ok_reply()).await;
            let (tx, rx) = watch::channel(state);
            let d = Socks5UpstreamDialer::new(rx);
            let ready = tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(100)).await;
                tx.send_replace(TunnelState::Connecting);
                tokio::time::sleep(Duration::from_millis(100)).await;
                tx.send_replace(TunnelState::Ready(addr));
                tx
            });
            assert_payload(d.connect("example.test", 80, T).await.unwrap()).await;
            server.await.unwrap();
            drop(ready.await.unwrap());
        }
    }

    #[tokio::test]
    async fn fails_when_the_tunnel_stays_down_past_the_timeout() {
        for (state, message) in down_states().into_iter().zip(["connecting", "ssh exited"]) {
            let (_tx, rx) = watch::channel(state);
            let d = Socks5UpstreamDialer::new(rx);
            let timeout = Duration::from_millis(150);
            let started = Instant::now();
            let err = d.connect("example.test", 80, timeout).await.unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::NotConnected);
            assert!(err.to_string().contains(message), "{err}");
            assert!(started.elapsed() >= timeout);
        }
    }

    #[tokio::test]
    async fn the_wait_counts_against_the_connect_timeout() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (tx, rx) = watch::channel(TunnelState::Connecting);
        let d = Socks5UpstreamDialer::new(rx);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(500)).await;
            tx.send_replace(TunnelState::Ready(addr));
            tokio::time::sleep(T).await;
        });
        let started = Instant::now();
        let err = d
            .connect("example.test", 80, Duration::from_millis(600))
            .await
            .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::TimedOut);
        let elapsed = started.elapsed();
        assert!(
            elapsed < Duration::from_millis(1000),
            "the silent proxy got a fresh timeout after the wait: {elapsed:?}"
        );
        drop(listener);
    }

    #[test]
    fn rejects_unencodable_hosts() {
        for host in [String::new(), "a".repeat(256), "[not-ipv6]".to_owned()] {
            let err = encode_connect_request(&host, 80).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
        }
        assert!(encode_connect_request(&"a".repeat(255), 80).is_ok());
    }
}
