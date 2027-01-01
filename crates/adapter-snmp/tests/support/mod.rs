//! An SNMP agent in the test process, on the agent of async-snmp, which serves the objects a test
//! gives it and records each request it sees; and the collector that queries it.
//!
//! The objects are this project's own test data. The tests that build on this module write their
//! identifiers as literals of their own, read from the MIBs and RFCs themselves, never through the
//! constants of `src/mib.rs`: a wrong identifier of the adapter then fails them.
//!
//! The start of the agent, its users, and its writer follow `tests/common/agent.rs` of
//! imedge-adapter-snmp of IMEdge, MIT, see NOTICE.

#![allow(dead_code, clippy::missing_panics_doc)]

use std::collections::BTreeMap;
use std::convert::Infallible;
use std::net::{SocketAddr, UdpSocket};
use std::ops::Bound;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use adapter_snmp::{Settings, Snmp};
use async_snmp::agent::Agent as SnmpAgent;
use async_snmp::handler::{
    BoxFuture, GetNextResult, GetResult, HandlerResult, MibHandler, RequestContext, SetHandler,
    SetRequest, SetResult, SetValidationError,
};
use async_snmp::v3::{AuthoritativeEngine, DesSaltState};
use async_snmp::{
    AuthProtocol, ListenerSource, Oid, PduType, PrivProtocol, UsmUser, UsmUserEntry, Value, VarBind,
};
use collector::{Collector, Rates};
use core_app::ScanDispatch;
use core_model::schema::collect::failure::v1::Failure;
use core_model::{
    Auth, Batch, Cipher, Credential, Digest, Job, Kind, Observation, Privacy, Secret, Security,
};
use prost::Message;

/// The engine ID of every agent of the tests.
pub const ENGINE_ID: &[u8] = b"\x80\x00\x1f\x88\x04scout-test";
/// The same, as the subject of an observation names it.
pub const ENGINE_HEX: &str = "80001f880473636f75742d74657374";

pub const COMMUNITY: &str = "test-community";
pub const AUTH_PASSWORD: &str = "test-auth-password";
pub const PRIV_PASSWORD: &str = "test-priv-password";

/// The SNMPv3 users of every agent: each with authentication and privacy.
pub const USERS: [(&str, Digest, Cipher); 6] = [
    ("sha-aes", Digest::Sha256, Cipher::Aes128),
    ("md5-des", Digest::Md5, Cipher::Des),
    ("sha-3des", Digest::Sha1, Cipher::TripleDes),
    ("sha224-aes192", Digest::Sha224, Cipher::Aes192),
    ("sha384-aes256", Digest::Sha384, Cipher::Aes256),
    ("sha512-aes256", Digest::Sha512, Cipher::Aes256),
];

/// The subtrees the agent serves its objects in: MIB-2, LLDP-MIB, and CISCO-CDP-MIB.
pub const SUBTREES: [&[u32]; 3] = [
    &[1, 3, 6, 1, 2, 1],
    &[1, 0, 8802, 1, 1, 2],
    &[1, 3, 6, 1, 4, 1, 9, 9, 23],
];

/// The subtree of IEEE8023-LAG-MIB, `lagMIB` `1.2.840.10006.300.43`, which the agent serves its
/// objects in too.
pub const LAG_MIB: &[u32] = &[1, 2, 840, 10_006, 300, 43];

/// The objects an agent serves, by their identifier.
pub type Objects = BTreeMap<Vec<u32>, Value>;

/// A request the agent saw: when, its request ID, its kind, and the first object it names.
#[derive(Clone, Debug)]
pub struct Seen {
    pub at: Instant,
    pub request_id: i32,
    pub pdu: PduType,
    pub oid: Vec<u32>,
}

/// Whether the agent leaves the GetNext after an object unanswered for a while.
type Stall = dyn Fn(&[u32]) -> bool + Send + Sync;

/// The handler of the subtrees of an agent, and the writer of its sets, which writes nothing.
struct Handler {
    objects: Arc<Mutex<Objects>>,
    seen: Arc<Mutex<Vec<Seen>>>,
    stall: Arc<Stall>,
}

impl Handler {
    fn record(&self, ctx: &RequestContext, oid: &Oid) {
        let mut seen = self.seen.lock().unwrap();
        if !seen.iter().any(|s| s.request_id == ctx.request_id()) {
            seen.push(Seen {
                at: Instant::now(),
                request_id: ctx.request_id(),
                pdu: ctx.pdu_type(),
                oid: oid.arcs().to_vec(),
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
        self.record(ctx, oid);
        let value = self.objects.lock().unwrap().get(oid.arcs()).cloned();
        Box::pin(async move { Ok(value.map_or(GetResult::NoSuchObject, GetResult::Value)) })
    }

    fn get_next<'a>(
        &'a self,
        ctx: &'a RequestContext,
        prefix: &'a Oid,
        oid: &'a Oid,
        before: Option<&'a Oid>,
    ) -> BoxFuture<'a, HandlerResult<GetNextResult>> {
        self.record(ctx, oid);
        let stall = (self.stall)(oid.arcs());
        let next = self
            .objects
            .lock()
            .unwrap()
            .range::<[u32], _>((Bound::Excluded(oid.arcs()), Bound::Unbounded))
            .find(|(oid, _)| oid.starts_with(prefix.arcs()))
            .filter(|(oid, _)| before.is_none_or(|bound| oid.as_slice() < bound.arcs()))
            .map(|(oid, value)| VarBind::new(Oid::from_slice(oid), value.clone()));
        Box::pin(async move {
            if stall {
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
            Ok(next.map_or(GetNextResult::EndOfMibView, GetNextResult::Value))
        })
    }
}

impl SetHandler for Handler {
    fn set<'a>(&'a self, request: SetRequest<'a>) -> BoxFuture<'a, SetResult> {
        let first = request.bindings().next().expect("a set has a binding");
        self.record(request.context(), first.oid());
        Box::pin(async move { Err(first.reject(SetValidationError::NotWritable)) })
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
        Self::serving(objects, stall, &USERS)
    }

    /// The same, with the community and these users alone.
    fn serving(
        objects: Objects,
        stall: impl Fn(&[u32]) -> bool + Send + Sync + 'static,
        users: &[(&str, Digest, Cipher)],
    ) -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let objects = Arc::new(Mutex::new(objects));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let stall: Arc<Stall> = Arc::new(stall);
        let handler = Arc::new(Handler {
            objects: Arc::clone(&objects),
            seen: Arc::clone(&seen),
            stall,
        });
        let (agent, runner, _) = runtime.block_on(async {
            let mut builder = SnmpAgent::builder()
                .listener(ListenerSource::udp("127.0.0.1:0"))
                .community(COMMUNITY.as_bytes())
                .authoritative_engine(
                    AuthoritativeEngine::install(ENGINE_ID.to_vec(), |_| Ok::<(), Infallible>(()))
                        .unwrap(),
                )
                .des_salt_state(DesSaltState::install(|_| Ok::<(), Infallible>(())).unwrap())
                .allow_all_access()
                .set_handler(Arc::clone(&handler) as _);
            for prefix in SUBTREES.into_iter().chain([LAG_MIB]) {
                builder = builder.read_handler(Oid::from_slice(prefix), Arc::clone(&handler) as _);
            }
            for &(user, digest, cipher) in users {
                let user = UsmUser::new(user.as_bytes().to_vec())
                    .auth_priv(
                        auth_protocol(digest),
                        AUTH_PASSWORD,
                        priv_protocol(cipher),
                        PRIV_PASSWORD,
                    )
                    .unwrap()
                    .localize(ENGINE_ID.to_vec())
                    .unwrap();
                builder = builder.usm_user(UsmUserEntry::for_engine(ENGINE_ID, user).unwrap());
            }
            builder.prepare().await.unwrap().into_parts()
        });
        let address = agent.bound_addresses()[0].local_addr;
        // The runner serves while the handle of the agent lives.
        runtime.spawn(async move {
            let _agent = agent;
            runner.run().await
        });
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

/// A relay on a port of 127.0.0.1 in front of an agent. It notes when each datagram reaches it
/// on its way to the agent, engine discoveries included, which the agent's handler never sees,
/// and passes every datagram on in both directions, for one client at a time.
pub struct Relay {
    pub address: SocketAddr,
    arrivals: Arc<Mutex<Vec<Instant>>>,
    stop: Arc<AtomicBool>,
    threads: Vec<JoinHandle<()>>,
}

impl Relay {
    /// A relay to the agent at the address.
    pub fn to(agent: SocketAddr) -> Self {
        let outer = UdpSocket::bind("127.0.0.1:0").unwrap();
        let inner = UdpSocket::bind("127.0.0.1:0").unwrap();
        inner.connect(agent).unwrap();
        for socket in [&outer, &inner] {
            socket
                .set_read_timeout(Some(Duration::from_millis(20)))
                .unwrap();
        }
        let address = outer.local_addr().unwrap();
        let arrivals = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let client: Arc<Mutex<Option<SocketAddr>>> = Arc::default();
        let (outer_in, inner_in) = (outer.try_clone().unwrap(), inner.try_clone().unwrap());
        let forward = {
            let (arrivals, stop, client) = (arrivals.clone(), stop.clone(), client.clone());
            std::thread::spawn(move || {
                let mut buffer = vec![0; 65_535];
                while !stop.load(Ordering::Relaxed) {
                    if let Ok((n, from)) = outer_in.recv_from(&mut buffer) {
                        arrivals.lock().unwrap().push(Instant::now());
                        *client.lock().unwrap() = Some(from);
                        let _ = inner.send(&buffer[..n]);
                    }
                }
            })
        };
        let back = {
            let stop = stop.clone();
            std::thread::spawn(move || {
                let mut buffer = vec![0; 65_535];
                while !stop.load(Ordering::Relaxed) {
                    if let Ok(n) = inner_in.recv(&mut buffer) {
                        let to = *client.lock().unwrap();
                        if let Some(to) = to {
                            let _ = outer.send_to(&buffer[..n], to);
                        }
                    }
                }
            })
        };
        Self {
            address,
            arrivals,
            stop,
            threads: vec![forward, back],
        }
    }

    /// When each datagram from the client reached the relay, in order.
    pub fn arrivals(&self) -> Vec<Instant> {
        self.arrivals.lock().unwrap().clone()
    }
}

impl Drop for Relay {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

/// The most of the instants that one window of a second holds.
pub fn most_in_one_second(at: &[Instant]) -> usize {
    at.iter()
        .map(|start| {
            at.iter()
                .filter(|t| **t >= *start && t.duration_since(*start) < Duration::from_secs(1))
                .count()
        })
        .max()
        .unwrap_or(0)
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

/// The address of every agent of the tests.
pub const TARGET: &str = "127.0.0.1";

/// The identifier of the object under a prefix.
pub fn oid(prefix: &[u32], rest: &[u32]) -> Vec<u32> {
    prefix.iter().chain(rest).copied().collect()
}

/// A text as an octet string.
pub fn text(s: &str) -> Value {
    Value::OctetString(s.as_bytes().to_vec().into())
}

/// The job of the tests, on the agent.
pub fn job() -> Job {
    Job {
        run: "run-1".into(),
        scope: "lab".into(),
        target: TARGET.into(),
        hop: 0,
    }
}

/// What a job on the agent gives with the community of the tests, at the default rates.
pub fn dispatch(agent: &Agent) -> Batch {
    dispatch_with(agent, Rates::default(), &[community()])
}

/// What a job on the agent gives at these rates with these credentials.
pub fn dispatch_with(agent: &Agent, rates: Rates, credentials: &[Credential]) -> Batch {
    let state = tempfile::tempdir().unwrap();
    agent.collector(&state, rates).dispatch(&job(), credentials)
}

/// What a query of an agent cut off after one object gave: the batch, and each object the agent
/// answered, beside the object of the request it answered.
pub struct Cut {
    pub batch: Batch,
    pub answered: Vec<(Vec<u32>, Vec<u32>)>,
}

/// A query of an agent of the objects whose GetNext or GetBulk after the object `after` stays
/// unanswered: one row per request, the timeout of 300 ms of the cut tests, and no retry. The
/// agent has no user, whose keys would take most of the query's time to derive.
pub fn dispatch_cut(objects: Objects, after: Vec<u32>) -> Cut {
    let stalled = after.clone();
    let agent = Agent::serving(objects.clone(), move |oid| oid == stalled.as_slice(), &[]);
    let state = tempfile::tempdir().unwrap();
    let batch = agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[community()]);
    let walks = [PduType::GetNextRequest, PduType::GetBulkRequest];
    let answered = agent
        .seen()
        .into_iter()
        .filter(|seen| walks.contains(&seen.pdu) && seen.oid != after)
        .filter_map(|seen| {
            let after = Bound::Excluded(seen.oid.as_slice());
            let (next, _) = objects
                .range::<[u32], _>((after, Bound::Unbounded))
                .next()?;
            Some((seen.oid, next.clone()))
        })
        .collect();
    Cut { batch, answered }
}

/// The observations of the batch of that kind, of version 1.
pub fn of_kind<'a>(batch: &'a Batch, name: &str) -> Vec<&'a Observation> {
    batch
        .observations
        .iter()
        .filter(|o| o.kind == Some(Kind::of(name, 1)))
        .collect()
}

/// The payloads of the observations of the batch of that kind, decoded.
pub fn decoded<M: Message + Default>(batch: &Batch, name: &str) -> Vec<M> {
    of_kind(batch, name)
        .iter()
        .map(|o| M::decode(o.payload.as_slice()).unwrap())
        .collect()
}

/// The failures of the batch's failure list; the complete, empty list of a query without a failure
/// names none.
pub fn failures(batch: &Batch) -> Vec<Failure> {
    decoded::<Failure>(batch, "collect.failure")
        .into_iter()
        .filter(|f| !f.step.is_empty())
        .collect()
}

/// The failures of the batch of one step. A test of one list asserts the failures of its own
/// step, and nothing about those of other steps (docs/CONVENTIONS.md).
pub fn failures_of(batch: &Batch, step: &str) -> Vec<Failure> {
    failures(batch)
        .into_iter()
        .filter(|f| f.step == step)
        .collect()
}

/// Asserts that the batch holds one failure of the step, of a table cut off by a timeout of a
/// target that answered.
#[track_caller]
pub fn assert_cut_off(batch: &Batch, step: &str) {
    let [failure] = failures_of(batch, step)
        .try_into()
        .unwrap_or_else(|f| panic!("one failure of {step}: {f:?}"));
    assert!(failure.answered, "{failure:?}");
    assert!(failure.reason.contains("timeout"), "{failure:?}");
}
