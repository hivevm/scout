//! A client that does not finish the head of its request is closed after 30 seconds, so that no
//! one without a token holds connections open for ever (API-rest-on-axum-with-tokens §4). The
//! runtime's clock is paused and moves on when the runtime waits, so the test takes no 30 s.

mod common;

use std::time::Duration;

use adapter_rest::{Listen, Server};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{Instant, timeout};

async fn serve() -> std::net::SocketAddr {
    let (services, _) = common::services();
    let listen = Listen {
        address: "127.0.0.1:0".parse().unwrap(),
        tls: None,
    };
    let server = Server::bind(&listen, services).unwrap();
    let address = server.local_addr().unwrap();
    tokio::spawn(server.serve());
    address
}

// Verifies: API-rest-on-axum-with-tokens
#[tokio::test(start_paused = true)]
async fn a_request_head_not_finished_in_30_seconds_is_closed() {
    let address = serve().await;
    let mut stream = TcpStream::connect(address).await.unwrap();
    stream
        .write_all(b"GET /api/v1/scopes HTTP/1.1\r\nHost: loc")
        .await
        .unwrap();
    let started = Instant::now();
    let mut rest = Vec::new();
    let closed = timeout(Duration::from_secs(120), stream.read_to_end(&mut rest)).await;
    assert!(closed.is_ok(), "the connection is open after 120 s");
    let waited = started.elapsed();
    assert!(
        (Duration::from_secs(30)..Duration::from_secs(31)).contains(&waited),
        "closed after {waited:?}"
    );
}
