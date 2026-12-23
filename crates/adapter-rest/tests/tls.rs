//! The API over rustls TLS, with a certificate made at test time: a request with a valid token
//! succeeds through the handshake (API-rest-on-axum-with-tokens §3). The ports are a stub here;
//! the HTTP tests in `crates/app/tests/rest.rs` run against the wired application.

mod common;

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;

use adapter_rest::{Listen, Server, Tls};
use rustls::pki_types::{CertificateDer, ServerName};

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn a_request_over_tls_with_a_generated_certificate_succeeds() {
    let made = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    // A directory of a name no other user can foresee, removed also when an assertion fails.
    let dir = tempfile::TempDir::new().unwrap();
    let certificate = dir.path().join("cert.pem");
    let key = dir.path().join("key.pem");
    std::fs::write(&certificate, made.cert.pem()).unwrap();
    std::fs::write(&key, made.signing_key.serialize_pem()).unwrap();

    let (services, secret) = common::services();
    // With a certificate, the server may listen on an address other than loopback (§4).
    let listen = Listen {
        address: "0.0.0.0:0".parse().unwrap(),
        tls: Some(Tls { certificate, key }),
    };
    let server = Server::bind(&listen, services).unwrap();
    let port = server.local_addr().unwrap().port();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.spawn(server.serve());

    let mut roots = rustls::RootCertStore::empty();
    roots
        .add(CertificateDer::from(made.cert.der().to_vec()))
        .unwrap();
    #[expect(
        deprecated,
        reason = "the provider of API-rest-on-axum-with-tokens §3, which rustls 0.23.48 deprecates"
    )]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let name = ServerName::try_from("localhost").unwrap();
    let connection = rustls::ClientConnection::new(Arc::new(config), name).unwrap();
    let socket = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let mut stream = rustls::StreamOwned::new(connection, socket);
    let request = format!(
        "GET /api/v1/scopes HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
         Authorization: Bearer {}\r\n\r\n",
        secret
    );
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    // A peer that closes without close_notify ends the stream with an error after the response.
    let _ = stream.read_to_string(&mut response);

    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
    assert!(response.ends_with(r#"{"items":[]}"#), "{response}");
}
