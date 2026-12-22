//! The requests of one query of one target with one credential: Get and GetBulk, each sent after
//! the pace allows it. There is no Set.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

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
    target: Target,
}

/// A column read by GetBulk: its rows, as the index after the column and the value, and why it
/// stopped short, if it did.
pub(crate) struct Column {
    pub rows: Vec<(Vec<u32>, Value)>,
    pub cut: Option<String>,
}

impl<'a> Session<'a> {
    pub fn new(
        client: &'a Client,
        settings: &'a Settings,
        pace: &'a Pace<'a>,
        address: IpAddr,
        credential: &Credential,
    ) -> Self {
        Self {
            client,
            settings,
            pace,
            target: Target {
                address: SocketAddr::new(address, settings.port),
                credential: Arc::new(credential_of(credential)),
                timeout: None,
            },
        }
    }

    /// The values of the objects, in their order.
    pub fn get(&self, objects: &[&[u32]]) -> Result<Vec<VarBind>, String> {
        let oids = objects.iter().map(|o| Oid::new(o.to_vec())).collect();
        self.request(&Operation::Get(oids))
    }

    /// The rows of one column, read by GetBulk to its end or until a request fails.
    pub fn column(&self, column: &[u32]) -> Column {
        let mut rows = Vec::new();
        let mut last = Oid::new(column.to_vec());
        loop {
            let operation = Operation::GetBulk {
                non_repeaters: 0,
                max_repetitions: self.settings.repetitions.max(1),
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

    /// Sends the operation once, and again after each timeout while retries are left, each time
    /// after the pace allows it.
    fn request(&self, operation: &Operation) -> Result<Vec<VarBind>, String> {
        let mut attempt = 0;
        loop {
            self.pace.wait();
            let answer = self
                .client
                .query(operation, std::slice::from_ref(&self.target))
                .pop()
                .unwrap_or(Err(Error::Stopped {
                    target: self.target.address,
                }));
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
