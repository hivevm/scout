//! An SNMP agent in the test process, on the agent of async-snmp, which serves the objects a test
//! gives it and records each request it sees; and the collector that queries it.
//!
//! The objects are this project's own test data. Their identifiers come from the MIBs the adapter
//! names in `src/mib.rs`.

#![allow(dead_code, clippy::missing_panics_doc)]

use std::collections::BTreeMap;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::ops::Bound;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use adapter_snmp::{Settings, Snmp};
use async_snmp::agent::Agent as SnmpAgent;
use async_snmp::handler::{
    BoxFuture, GetNextResult, GetResult, HandlerResult, MibHandler, RequestContext, SetTestResult,
};
use async_snmp::v3::{AuthoritativeEngine, DesSaltState};
use async_snmp::{AuthProtocol, Oid, PduType, PrivProtocol, Value, VarBind};
use collector::{Collector, Rates};
use core_model::{Auth, Cipher, Credential, Digest, Privacy, Secret, Security};

/// The engine ID of every agent of the tests.
pub const ENGINE_ID: &[u8] = b"\x80\x00\x1f\x88\x04scout-test";
/// The same, as the subject of an observation names it.
pub const ENGINE_HEX: &str = "80001f880473636f75742d74657374";

pub const COMMUNITY: &str = "test-community";
pub const AUTH_PASSWORD: &str = "test-auth-password";
pub const PRIV_PASSWORD: &str = "test-priv-password";

/// The SNMPv3 users of every agent: each with authentication and privacy.
pub const USERS: [(&str, Digest, Cipher); 3] = [
    ("sha-aes", Digest::Sha256, Cipher::Aes128),
    ("md5-des", Digest::Md5, Cipher::Des),
    ("sha-3des", Digest::Sha1, Cipher::TripleDes),
];

/// The objects an agent serves, by their identifier.
pub type Objects = BTreeMap<Vec<u32>, Value>;

/// A request the agent saw: when, its request ID, and its kind.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub at: Instant,
    pub request_id: i32,
    pub pdu: PduType,
}

/// Whether the agent leaves the GetNext after an object unanswered for a while.
type Stall = dyn Fn(&[u32]) -> bool + Send + Sync;

struct Handler {
    objects: Arc<Mutex<Objects>>,
    seen: Arc<Mutex<Vec<Seen>>>,
    stall: Arc<Stall>,
}

impl Handler {
    fn record(&self, ctx: &RequestContext) {
        let mut seen = self.seen.lock().unwrap();
        if !seen.iter().any(|s| s.request_id == ctx.request_id()) {
            seen.push(Seen {
                at: Instant::now(),
                request_id: ctx.request_id(),
                pdu: ctx.pdu_type(),
            });
        }
    }
}

impl MibHandler for Handler {
    fn get<'a>(
        &'a self,
        ctx: &'a RequestContext,
        oid: &'a Oid,
    ) -> BoxFuture<'a, HandlerResult<GetResult>> {
        self.record(ctx);
        let value = self.objects.lock().unwrap().get(oid.arcs()).cloned();
        Box::pin(async move { Ok(value.map_or(GetResult::NoSuchObject, GetResult::Value)) })
    }

    fn get_next<'a>(
        &'a self,
        ctx: &'a RequestContext,
        oid: &'a Oid,
    ) -> BoxFuture<'a, HandlerResult<GetNextResult>> {
        self.record(ctx);
        let stall = (self.stall)(oid.arcs());
        let next = self
            .objects
            .lock()
            .unwrap()
            .range::<[u32], _>((Bound::Excluded(oid.arcs()), Bound::Unbounded))
            .next()
            .map(|(oid, value)| VarBind::new(Oid::from_slice(oid), value.clone()));
        Box::pin(async move {
            if stall {
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
            Ok(next.map_or(GetNextResult::EndOfMibView, GetNextResult::Value))
        })
    }

    fn test_set<'a>(
        &'a self,
        ctx: &'a RequestContext,
        _: &'a Oid,
        _: &'a Value,
    ) -> BoxFuture<'a, SetTestResult> {
        self.record(ctx);
        Box::pin(async { Err(async_snmp::handler::SetTestError::NotWritable) })
    }
}

/// An agent in the test process, answering on a port of 127.0.0.1.
pub struct Agent {
    runtime: Option<tokio::runtime::Runtime>,
    pub address: SocketAddr,
    pub objects: Arc<Mutex<Objects>>,
    pub seen: Arc<Mutex<Vec<Seen>>>,
}

impl Agent {
    /// An agent of the objects, with the community and the users of the tests.
    pub fn start(objects: Objects) -> Self {
        Self::stalling(objects, |_| false)
    }

    /// An agent that leaves each GetNext after an object the `stall` names unanswered for
    /// three seconds.
    pub fn stalling(
        objects: Objects,
        stall: impl Fn(&[u32]) -> bool + Send + Sync + 'static,
    ) -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let objects = Arc::new(Mutex::new(objects));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let handler = Arc::new(Handler {
            objects: Arc::clone(&objects),
            seen: Arc::clone(&seen),
            stall: Arc::new(stall),
        });
        let agent = runtime.block_on(async {
            let mut builder = SnmpAgent::builder()
                .bind("127.0.0.1:0")
                .community(COMMUNITY.as_bytes())
                .authoritative_engine(
                    AuthoritativeEngine::install(ENGINE_ID.to_vec(), |_| Ok::<(), Infallible>(()))
                        .unwrap(),
                )
                .des_salt_state(DesSaltState::install(|_| Ok::<(), Infallible>(())).unwrap())
                .handler(Oid::from_slice(&[1, 3, 6, 1, 2, 1]), handler)
                .allow_all_access();
            for (user, digest, cipher) in USERS {
                builder = builder
                    .usm_user(user, |u| {
                        u.auth_priv(
                            auth_protocol(digest),
                            AUTH_PASSWORD,
                            priv_protocol(cipher),
                            PRIV_PASSWORD,
                        )
                    })
                    .unwrap();
            }
            Arc::new(builder.build().await.unwrap())
        });
        let address = agent.local_addr();
        let running = Arc::clone(&agent);
        runtime.spawn(async move { running.run().await });
        Self {
            runtime: Some(runtime),
            address,
            objects,
            seen,
        }
    }

    /// The requests the agent saw, in the order it saw them.
    pub fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }

    /// A collector that queries this agent at the rates.
    pub fn collector(&self, state: &tempfile::TempDir, rates: Rates) -> Collector<Snmp> {
        self.collector_with(state, rates, |_| {})
    }

    /// A collector that queries this agent, with settings the caller changes.
    pub fn collector_with(
        &self,
        state: &tempfile::TempDir,
        rates: Rates,
        change: impl FnOnce(&mut Settings),
    ) -> Collector<Snmp> {
        let mut settings = Settings::new(state.path().to_path_buf());
        settings.port = self.address.port();
        settings.timeout = Duration::from_millis(500);
        change(&mut settings);
        Collector::new("test-collector", Snmp::open(settings).unwrap(), rates)
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

fn auth_protocol(digest: Digest) -> AuthProtocol {
    match digest {
        Digest::Md5 => AuthProtocol::Md5,
        Digest::Sha1 => AuthProtocol::Sha1,
        Digest::Sha224 => AuthProtocol::Sha224,
        Digest::Sha256 => AuthProtocol::Sha256,
        Digest::Sha384 => AuthProtocol::Sha384,
        Digest::Sha512 => AuthProtocol::Sha512,
    }
}

fn priv_protocol(cipher: Cipher) -> PrivProtocol {
    match cipher {
        Cipher::Des => PrivProtocol::Des,
        Cipher::TripleDes => PrivProtocol::Des3,
        Cipher::Aes128 => PrivProtocol::Aes128,
        Cipher::Aes192 => PrivProtocol::Aes192Blumenthal,
        Cipher::Aes256 => PrivProtocol::Aes256Blumenthal,
    }
}

/// The community of the tests.
pub fn community() -> Credential {
    Credential::Community(Secret::new(COMMUNITY))
}

/// The user of the tests of that name, with the passwords of the tests.
pub fn user(name: &str) -> Credential {
    let (_, digest, cipher) = USERS.into_iter().find(|(u, ..)| *u == name).unwrap();
    user_with(name, digest, cipher, AUTH_PASSWORD)
}

/// A user with the given authentication password.
pub fn user_with(name: &str, digest: Digest, cipher: Cipher, auth_password: &str) -> Credential {
    Credential::User {
        name: name.into(),
        security: Security::AuthPriv(
            Auth {
                digest,
                password: Secret::new(auth_password),
            },
            Privacy {
                cipher,
                password: Secret::new(PRIV_PASSWORD),
            },
        ),
    }
}
