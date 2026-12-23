//! The API over rustls TLS, with a certificate made at test time: a request with a valid token
//! succeeds through the handshake (API-rest-on-axum-with-tokens §3). The ports are a stub here;
//! the HTTP tests in `crates/app/tests/rest.rs` run against the wired application.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

use adapter_rest::{Listen, Server, Services, Tls, create_token};
use core_app::{
    DefineError, DeviceFilter, Inquiry, IntakeError, LinkFilter, ObservationIntake, Page, Paged,
    QueryError, Receipt, Role, ScopeDefinition, ScopedLink, StoreError, Token, TokenHash, Tokens,
};
use core_model::{Batch, Device, Scope};
use rustls::pki_types::{CertificateDer, ServerName};

/// Ports that list nothing and keep tokens in memory.
#[derive(Default)]
struct Stub {
    tokens: Mutex<Vec<Token>>,
}

impl Inquiry for Stub {
    fn devices(&self, _: &DeviceFilter, _: Page) -> Result<Paged<Device>, QueryError> {
        Ok(Paged {
            items: Vec::new(),
            total: 0,
        })
    }

    fn links(&self, _: &LinkFilter, _: Page) -> Result<Paged<ScopedLink>, QueryError> {
        Ok(Paged {
            items: Vec::new(),
            total: 0,
        })
    }

    fn scopes(&self) -> Result<Vec<Scope>, QueryError> {
        Ok(Vec::new())
    }
}

impl ScopeDefinition for Stub {
    fn define_scope(&self, _: &Scope) -> Result<(), DefineError> {
        Ok(())
    }
}

impl ObservationIntake for Stub {
    fn submit(&self, _: Batch) -> Result<Receipt, IntakeError> {
        Ok(Receipt::default())
    }
}

impl Tokens for Stub {
    fn add_token(&self, token: &Token) -> Result<bool, StoreError> {
        self.tokens.lock().unwrap().push(token.clone());
        Ok(true)
    }

    fn token(&self, hash: &TokenHash) -> Result<Option<Token>, StoreError> {
        let tokens = self.tokens.lock().unwrap();
        Ok(tokens.iter().find(|t| &t.hash == hash).cloned())
    }

    fn tokens(&self) -> Result<Vec<Token>, StoreError> {
        Ok(self.tokens.lock().unwrap().clone())
    }

    fn revoke_token(&self, _: &str) -> Result<bool, StoreError> {
        Ok(false)
    }

    fn delete_token(&self, _: &str) -> Result<bool, StoreError> {
        Ok(false)
    }
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn a_request_over_tls_with_a_generated_certificate_succeeds() {
    let made = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    let dir = std::env::temp_dir().join(format!("adapter-rest-tls-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let certificate = dir.join("cert.pem");
    let key = dir.join("key.pem");
    std::fs::write(&certificate, made.cert.pem()).unwrap();
    std::fs::write(&key, made.signing_key.serialize_pem()).unwrap();

    let stub = Arc::new(Stub::default());
    let secret = create_token(&*stub, "reader", Role::Read).unwrap();
    let services = Services {
        inquiry: stub.clone(),
        scopes: stub.clone(),
        intake: stub.clone(),
        tokens: stub,
    };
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
        secret.expose()
    );
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    // A peer that closes without close_notify ends the stream with an error after the response.
    let _ = stream.read_to_string(&mut response);
    std::fs::remove_dir_all(&dir).unwrap();

    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
    assert!(response.ends_with(r#"{"items":[]}"#), "{response}");
}
