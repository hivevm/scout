//! A port that fails: the API answers 500 with a fixed message and nothing of the cause, before
//! the token is known and after (API-rest-on-axum-with-tokens §9).

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::{Arc, Mutex};

use adapter_rest::{Listen, Server, Services, create_token};
use core_app::{
    CredentialEntry, CredentialError, Credentials, DefineError, DeviceFilter, Inquiry, IntakeError,
    LinkFilter, ObservationIntake, Page, Paged, QueryError, Receipt, Role, RunError, RunStatus,
    Runs, ScopeDefinition, ScopedLink, SealError, StoreError, Token, TokenChange, TokenHash,
    Tokens,
};
use core_model::{AddressRange, Batch, Credential, Device, Scope};

/// What a failing store says: the kind of text SQLite gives, naming a table and a token.
const CAUSE: &str = "no such table: tokens; the stored hash of token admin is not 32 bytes";

fn failed() -> StoreError {
    StoreError(CAUSE.into())
}

/// Ports whose every query fails; tokens fail to be found while `tokens_fail` is set. A token is
/// added while none is stored, so that the test has one, and fails to be added after. While
/// `lab_listed` is set, the scopes list `lab`, so that a correction reaches the intake.
#[derive(Default)]
struct Failing {
    tokens: Mutex<Vec<Token>>,
    tokens_fail: Mutex<bool>,
    lab_listed: Mutex<bool>,
}

impl Inquiry for Failing {
    fn devices(&self, _: &DeviceFilter, _: Page) -> Result<Paged<Device>, QueryError> {
        Err(QueryError::Store(failed()))
    }

    fn links(&self, _: &LinkFilter, _: Page) -> Result<Paged<ScopedLink>, QueryError> {
        Err(QueryError::Store(failed()))
    }

    fn locations(
        &self,
        _: &core_app::LocationFilter,
        _: Page,
    ) -> Result<Paged<core_app::ScopedLocation>, QueryError> {
        Err(QueryError::Store(failed()))
    }

    fn moves(
        &self,
        _: &core_app::LocationFilter,
        _: Page,
    ) -> Result<Paged<core_app::ScopedMove>, QueryError> {
        Err(QueryError::Store(failed()))
    }

    fn scopes(&self) -> Result<Vec<Scope>, QueryError> {
        if *self.lab_listed.lock().unwrap() {
            return Ok(vec![Scope::named(core_model::Name::new("lab").unwrap())]);
        }
        Err(QueryError::Store(failed()))
    }
}

impl ScopeDefinition for Failing {
    fn define_scope(&self, _: &Scope) -> Result<(), DefineError> {
        Err(DefineError::Store(failed()))
    }
}

impl ObservationIntake for Failing {
    fn submit(&self, _: Batch) -> Result<Receipt, IntakeError> {
        Err(IntakeError::Store(failed()))
    }
}

impl Tokens for Failing {
    fn add_token(&self, token: &Token) -> Result<bool, StoreError> {
        let mut tokens = self.tokens.lock().unwrap();
        if !tokens.is_empty() {
            return Err(failed());
        }
        tokens.push(token.clone());
        Ok(true)
    }

    fn token(&self, hash: &TokenHash) -> Result<Option<Token>, StoreError> {
        if *self.tokens_fail.lock().unwrap() {
            return Err(failed());
        }
        let tokens = self.tokens.lock().unwrap();
        Ok(tokens.iter().find(|t| &t.hash == hash).cloned())
    }

    fn tokens(&self) -> Result<Vec<Token>, StoreError> {
        Err(failed())
    }

    fn revoke_token(&self, _: &core_model::Name) -> Result<TokenChange, StoreError> {
        Err(failed())
    }

    fn delete_token(&self, _: &core_model::Name) -> Result<TokenChange, StoreError> {
        Err(failed())
    }
}

/// The keyring fails: a new credential with the sealer, the others with the store.
impl Runs for Failing {
    fn start(&self, _: &str, _: Option<Vec<AddressRange>>) -> Result<RunStatus, RunError> {
        Err(RunError::Store(failed()))
    }

    fn status(&self, _: &str) -> Option<RunStatus> {
        None
    }
}

impl Credentials for Failing {
    fn add_credential(
        &self,
        _: &str,
        _: &str,
        _: &Credential,
    ) -> Result<CredentialEntry, CredentialError> {
        Err(CredentialError::Seal(SealError::Random))
    }

    fn replace_credential(
        &self,
        _: &str,
        _: &str,
        _: &Credential,
    ) -> Result<CredentialEntry, CredentialError> {
        Err(CredentialError::Store(failed()))
    }

    fn delete_credential(&self, _: &str) -> Result<(), CredentialError> {
        Err(CredentialError::Store(failed()))
    }

    fn credentials(&self) -> Result<Vec<CredentialEntry>, StoreError> {
        Err(failed())
    }
}

fn send(address: SocketAddr, request: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

fn request(method: &str, path: &str, secret: &str, body: &str) -> String {
    format!(
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
         Authorization: Bearer {secret}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n{body}",
        body.len()
    )
}

// Verifies: API-rest-on-axum-with-tokens SEC-credentials-sealed-in-sqlite
#[test]
fn a_failing_store_answers_500_with_nothing_of_its_cause() {
    let failing = Arc::new(Failing::default());
    let secret = create_token(&*failing, "admin", Role::Administer).unwrap();
    let secret = secret.expose().to_owned();
    let services = Services {
        inquiry: failing.clone(),
        scopes: failing.clone(),
        intake: failing.clone(),
        tokens: failing.clone(),
        credentials: failing.clone(),
        runs: failing.clone(),
    };
    let listen = Listen {
        address: "127.0.0.1:0".parse().unwrap(),
        tls: None,
    };
    let server = Server::bind(&listen, services).unwrap();
    let address = server.local_addr().unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.spawn(server.serve());

    let correction =
        r#"{"scope":"lab","action":"merge","first":{"devices":["a"]},"second":{"devices":["b"]}}"#;
    let mut responses = vec![
        send(address, &request("GET", "/api/v1/devices", &secret, "")),
        send(address, &request("GET", "/api/v1/links", &secret, "")),
        send(address, &request("GET", "/api/v1/scopes", &secret, "")),
        send(
            address,
            &request(
                "PUT",
                "/api/v1/scopes/lab",
                &secret,
                r#"{"ranges":["192.0.2.0/24"]}"#,
            ),
        ),
        send(
            address,
            &request("POST", "/api/v1/corrections", &secret, correction),
        ),
        send(address, &request("GET", "/api/v1/tokens", &secret, "")),
        send(
            address,
            &request("POST", "/api/v1/runs", &secret, r#"{"scope":"lab"}"#),
        ),
        send(
            address,
            &request(
                "POST",
                "/api/v1/tokens",
                &secret,
                r#"{"name":"second","role":"read"}"#,
            ),
        ),
        send(
            address,
            &request("POST", "/api/v1/tokens/admin/revoke", &secret, ""),
        ),
        send(
            address,
            &request("DELETE", "/api/v1/tokens/admin", &secret, ""),
        ),
    ];
    // The scope of a correction and of a link is defined, and the intake fails.
    *failing.lab_listed.lock().unwrap() = true;
    responses.push(send(
        address,
        &request("POST", "/api/v1/corrections", &secret, correction),
    ));
    let link = r#"{"scope":"lab","ends":[{"device":"a","port":{"interface":1}},{"device":"b","port":{"interface":1}}]}"#;
    responses.push(send(
        address,
        &request("POST", "/api/v1/links", &secret, link),
    ));
    // The scope of a credential is defined, and the keyring fails
    // (SEC-credentials-sealed-in-sqlite). The community is the redaction marker of
    // SEC-secret-scan-as-declared-check: the keyring fails before it matters.
    let credential = r#"{"name":"c","scope":"lab","community":"REDACTED"}"#;
    for (method, path) in [
        ("GET", "/api/v1/credentials"),
        ("POST", "/api/v1/credentials"),
        ("PUT", "/api/v1/credentials/c"),
        ("DELETE", "/api/v1/credentials/c"),
    ] {
        responses.push(send(address, &request(method, path, &secret, credential)));
    }
    *failing.lab_listed.lock().unwrap() = false;
    // Before the token is known: the lookup of the token fails.
    *failing.tokens_fail.lock().unwrap() = true;
    responses.push(send(
        address,
        &request("GET", "/api/v1/scopes", &secret, ""),
    ));
    responses.push(send(
        address,
        &request("GET", "/api/v1/scopes", "scout_unknown", ""),
    ));

    for response in &responses {
        assert!(
            response.starts_with("HTTP/1.1 500 "),
            "a failing store gives 500: {response}"
        );
        let (_, body) = response.split_once("\r\n\r\n").unwrap();
        assert_eq!(body, r#"{"error":"the server failed"}"#, "{response}");
        assert!(!response.contains("table"), "{response}");
    }
}
