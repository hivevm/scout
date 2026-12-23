//! The requests of one query of one target with one credential: Get and GetBulk, each sent after
//! the pace allows it. There is no Set.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use collector::Pace;
use core_model::{Auth, Cipher, Credential, Digest, Privacy, Security};
use proto_snmp::{Client, Error, Oid, Operation, Target, Value, VarBind};

use crate::Settings;

/// The most rows one column may hold before its walk stops cut off.
const MOST_ROWS: usize = 100_000;

/// One target and one credential, with the client and the pace of the job.
pub(crate) struct Session<'a> {
    client: &'a Client,
    settings: &'a Settings,
    pace: &'a Pace<'a>,
    engines: &'a Engines,
    target: Target,
    v3: V3,
}

/// Whether a credential is of SNMPv3, and so may need the engine discovered first.
#[derive(Clone, Copy, PartialEq, Eq)]
enum V3 {
    /// A community: no engine.
    No,
    /// A user whose answers refresh the engine in the library.
    Authenticated,
    /// A user without authentication.
    Unauthenticated,
}

/// A column read by GetBulk: its rows, as the index after the column and the value, and why it
/// stopped short, if it did.
pub(crate) struct Column {
    pub rows: Vec<(Vec<u32>, Value)>,
    pub cut: Option<String>,
}

/// What answers the requests of a query: a target over the network, or, for the fuzz targets, a
/// script of answers. The decoding of a column's answers is the same for both.
pub(crate) trait Agent {
    /// Sends one request and returns the bindings of its answer, or why it failed.
    fn request(&self, operation: &Operation) -> Result<Vec<VarBind>, String>;

    /// How many rows of a column one GetBulk request asks for.
    fn repetitions(&self) -> u32;

    /// The values of the objects, in their order.
    fn get(&self, objects: &[&[u32]]) -> Result<Vec<VarBind>, String> {
        let oids = objects.iter().map(|o| Oid::new(o.to_vec())).collect();
        self.request(&Operation::Get(oids))
    }

    /// The rows of one column, read by GetBulk to its end or until a request fails.
    fn column(&self, column: &[u32]) -> Column {
        let mut rows = Vec::new();
        let mut last = Oid::new(column.to_vec());
        loop {
            let operation = Operation::GetBulk {
                non_repeaters: 0,
                max_repetitions: self.repetitions().max(1),
                oids: vec![last.clone()],
            };
            let bindings = match self.request(&operation) {
                Ok(bindings) => bindings,
                Err(reason) => {
                    return Column {
                        rows,
                        cut: Some(reason),
                    };
                }
            };
            if bindings.is_empty() {
                return Column { rows, cut: None };
            }
            for VarBind { oid, value } in bindings {
                let Some(index) = oid.arcs().strip_prefix(column) else {
                    return Column { rows, cut: None };
                };
                if matches!(value, Value::EndOfMibView) || index.is_empty() {
                    return Column { rows, cut: None };
                }
                if oid <= last {
                    let reason = "the device answered out of order".to_owned();
                    return Column {
                        rows,
                        cut: Some(reason),
                    };
                }
                if rows.len() == MOST_ROWS {
                    let reason = format!("the column holds more than {MOST_ROWS} rows");
                    return Column {
                        rows,
                        cut: Some(reason),
                    };
                }
                rows.push((index.to_vec(), value));
                last = oid;
            }
        }
    }
}

impl<'a> Session<'a> {
    pub fn new(
        client: &'a Client,
        settings: &'a Settings,
        pace: &'a Pace<'a>,
        engines: &'a Engines,
        address: IpAddr,
        credential: &Credential,
    ) -> Self {
        let v3 = match credential {
            Credential::Community(_) => V3::No,
            Credential::User {
                security: Security::None,
                ..
            } => V3::Unauthenticated,
            Credential::User { .. } => V3::Authenticated,
        };
        Self {
            client,
            settings,
            pace,
            engines,
            v3,
            target: Target {
                address: SocketAddr::new(address, settings.port),
                credential: Arc::new(credential_of(credential)),
                timeout: None,
            },
        }
    }
}

impl Agent for Session<'_> {
    fn repetitions(&self) -> u32 {
        self.settings.repetitions
    }

    /// Sends the operation once, and again after each timeout while retries are left, each time
    /// after the pace allows it. A v3 request whose engine the library may not know takes two
    /// slots of the pace, one for the engine discovery the library sends before it.
    ///
    /// At a rate of one per second the pair is itself two requests in one second; the rate per
    /// target holds for such a request from two per second on. A device whose agent restarted
    /// since its last answer gets one request more than the rate, once: the library repeats a
    /// request that the device reports as outside its time window, and the adapter cannot see
    /// that coming.
    fn request(&self, operation: &Operation) -> Result<Vec<VarBind>, String> {
        let mut attempt = 0;
        let address = self.target.address.ip();
        loop {
            let discovers = match self.v3 {
                V3::No => false,
                V3::Authenticated => !self.engines.known(address),
                V3::Unauthenticated => true,
            };
            let slot = if discovers {
                self.pace.wait_pair()
            } else {
                self.pace.wait()
            };
            let answer = self
                .client
                .query(operation, std::slice::from_ref(&self.target))
                .pop()
                .unwrap_or(Err(Error::Stopped {
                    target: self.target.address,
                }));
            drop(slot);
            if self.v3 == V3::Authenticated {
                self.engines.note(address, answer.is_ok());
            }
            match answer {
                Err(Error::Timeout { .. }) if attempt < self.settings.retries => attempt += 1,
                answer => return answer.map_err(|e| reason(&e)),
            }
        }
    }
}

/// Why a request failed, in words that name no secret.
fn reason(error: &Error) -> String {
    match error {
        Error::Timeout { .. } => "no answer within the timeout".into(),
        Error::Credential { reason, .. } => format!("the device refused the credentials: {reason}"),
        Error::Agent { status, .. } => format!("the device answered with the error {status}"),
        Error::NotInVersion { operation, .. } => {
            format!("the version of the credentials has no {operation}")
        }
        Error::Stopped { .. } => "the collector stopped".into(),
        Error::Failed { message, .. } => format!("the request failed: {message}"),
    }
}

fn credential_of(credential: &Credential) -> proto_snmp::Credential {
    let secret = |s: &core_model::Secret| proto_snmp::Secret::new(s.expose());
    match credential {
        Credential::Community(community) => proto_snmp::Credential::V2c {
            community: secret(community),
        },
        Credential::User { name, security } => proto_snmp::Credential::V3 {
            user: name.clone(),
            context: String::new(),
            security: match security {
                Security::None => proto_snmp::Security::NoAuthNoPriv,
                Security::Auth(Auth { digest, password }) => proto_snmp::Security::AuthNoPriv {
                    auth: digest_of(*digest),
                    auth_password: secret(password),
                },
                Security::AuthPriv(
                    Auth { digest, password },
                    Privacy {
                        cipher,
                        password: key,
                    },
                ) => proto_snmp::Security::AuthPriv {
                    auth: digest_of(*digest),
                    auth_password: secret(password),
                    privacy: cipher_of(*cipher),
                    priv_password: secret(key),
                },
            },
        },
    }
}

fn digest_of(digest: Digest) -> proto_snmp::AuthProtocol {
    match digest {
        Digest::Md5 => proto_snmp::AuthProtocol::Md5,
        Digest::Sha1 => proto_snmp::AuthProtocol::Sha1,
        Digest::Sha224 => proto_snmp::AuthProtocol::Sha224,
        Digest::Sha256 => proto_snmp::AuthProtocol::Sha256,
        Digest::Sha384 => proto_snmp::AuthProtocol::Sha384,
        Digest::Sha512 => proto_snmp::AuthProtocol::Sha512,
    }
}

fn cipher_of(cipher: Cipher) -> proto_snmp::PrivProtocol {
    match cipher {
        Cipher::Des => proto_snmp::PrivProtocol::Des,
        Cipher::TripleDes => proto_snmp::PrivProtocol::TripleDes,
        Cipher::Aes128 => proto_snmp::PrivProtocol::Aes128,
        Cipher::Aes192 => proto_snmp::PrivProtocol::Aes192,
        Cipher::Aes256 => proto_snmp::PrivProtocol::Aes256,
    }
}

/// How long after a target's last authenticated v3 answer the adapter believes the library still
/// knows its engine. The library forgets an engine 300 seconds after an authenticated answer last
/// refreshed it; this stays below that.
const ENGINE_KNOWN_FOR: Duration = Duration::from_secs(240);

/// The most targets the adapter believes the library knows the engine of. The library keeps
/// 100 000 engines and drops the oldest beyond that; this stays below it, since the library also
/// keeps engines of targets whose credentials failed.
const MOST_ENGINES: usize = 50_000;

/// The targets whose SNMPv3 engine the library is believed to know, so that a v3 request to one
/// of them sends no engine discovery before it.
///
/// A target is noted at each authenticated v3 answer, for `ENGINE_KNOWN_FOR`, and removed when a
/// v3 request to it fails in any way, since the library forgets the engine on some of those
/// failures. A user without authentication is never noted, since its answers do not refresh the
/// engine in the library. A v3 request to a target not noted may send a discovery first, so it
/// takes two slots of the pace.
#[derive(Default)]
pub(crate) struct Engines(Mutex<HashMap<IpAddr, Instant>>);

impl Engines {
    fn known(&self, target: IpAddr) -> bool {
        self.lock()
            .get(&target)
            .is_some_and(|since| since.elapsed() < ENGINE_KNOWN_FOR)
    }

    fn note(&self, target: IpAddr, answered: bool) {
        let mut known = self.lock();
        if !answered {
            known.remove(&target);
            return;
        }
        if known.len() >= MOST_ENGINES && !known.contains_key(&target) {
            known.clear();
        }
        known.insert(target, Instant::now());
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<IpAddr, Instant>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
