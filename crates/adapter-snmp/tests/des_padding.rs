//! A device that pads its DES and 3DES answers as pysnmp does: with `8 - len % 8` octets, so a
//! scoped PDU whose length is a multiple of 8 gets a whole block of 8.
//!
//! RFC 3414 §8.1.1.2 pads "as necessary" and the BER length of the scoped PDU marks its end, so
//! such an answer is valid. async-snmp 0.18.1 accepts at most 7 octets and drops it; the release
//! 0.20.2, which proto-snmp builds on, accepts 8 by its default decoding
//! (API-proto-snmp-on-the-release). The agent of async-snmp never pads so, so this responder does,
//! on the public interface of async-snmp.
//!
//! The strict decoding of async-snmp refuses such an answer, which a client of async-snmp with
//! that configuration shows; so the test cannot pass on an answer that needs no leniency.
//!
//! After `crates/proto-snmp/tests/des_padding.rs` of proto-snmp of IMEdge, MIT, see NOTICE: the
//! global data, the signed and encrypted answer, and the search for an aligned sysDescr follow it.

mod support;

use std::convert::Infallible;
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

use async_snmp::ber::Decoder;
use async_snmp::message::{MsgFlags, MsgGlobalData, ScopedPdu, V3Message, V3MessageData};
use async_snmp::v3::auth::authenticate_message;
use async_snmp::v3::{DesSaltState, LocalizedKey, PrivKey, UsmSecurityParams, report_oids};
use async_snmp::{
    AuthProtocol, Client, DecodeConfig, MessageSize, Oid, PduType, PrivProtocol, ResponsePdu,
    Retry, SecurityLevel, UsmConfig, Value, VarBind, Version,
};
use collector::Rates;
use core_app::ScanDispatch;
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::inventory::system::v1::System;
use core_model::{Auth, Batch, Cipher, Credential, Digest, Job, Kind, Privacy, Secret, Security};
use prost::Message;

const BOOTS: u32 = 1;
const TIME: u32 = 1_000;
const SYS_DESCR: [u32; 9] = [1, 3, 6, 1, 2, 1, 1, 1, 0];
const SYS_NAME: [u32; 9] = [1, 3, 6, 1, 2, 1, 1, 5, 0];

/// How the responder answers a user.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    /// With the objects asked.
    Objects,
    /// With the error status tooBig.
    TooBig,
    /// With a report that the request is not in the time window.
    Late,
}

/// A user of the responder, with its keys localized to the responder's engine.
struct User {
    name: &'static str,
    answer: Answer,
    auth: LocalizedKey,
    privacy: PrivKey,
}

/// The responder: it answers an engine discovery with a report, a Get of the system group with a
/// response whose scoped PDU is a multiple of 8 octets long, and every GetBulk with the end of
/// the view. It pads each encrypted answer with `8 - len % 8` octets. A request that does not
/// decrypt gets a report of it; the user `md5-des-too-big` gets the error status tooBig, and the
/// user `md5-des-late` a report that its request is not in the time window.
struct Responder {
    users: Vec<User>,
    salts: DesSaltState,
}

impl Responder {
    fn new() -> Self {
        let user = |name, cipher, answer| User {
            name,
            answer,
            auth: LocalizedKey::from_password(
                AuthProtocol::Md5,
                support::AUTH_PASSWORD.as_bytes(),
                support::ENGINE_ID,
            )
            .unwrap(),
            privacy: PrivKey::from_password(
                AuthProtocol::Md5,
                cipher,
                support::PRIV_PASSWORD.as_bytes(),
                support::ENGINE_ID,
            )
            .unwrap(),
        };
        Self {
            users: vec![
                user("md5-des", PrivProtocol::Des, Answer::Objects),
                user("md5-3des", PrivProtocol::Des3, Answer::Objects),
                user("md5-des-too-big", PrivProtocol::Des, Answer::TooBig),
                user("md5-des-late", PrivProtocol::Des, Answer::Late),
            ],
            salts: DesSaltState::install(|_| Ok::<(), Infallible>(())).unwrap(),
        }
    }

    fn answer(&self, datagram: &[u8]) -> Vec<u8> {
        let message = V3Message::decode(datagram.to_vec().into(), DecodeConfig::default())
            .unwrap()
            .value;
        match message.data() {
            V3MessageData::Plaintext(scoped) => report(
                &message,
                None,
                scoped.pdu.request_id(),
                report_oids::unknown_engine_ids(),
            ),
            V3MessageData::Encrypted(ciphertext) => self.response(&message, ciphertext),
        }
    }

    fn response(&self, message: &V3Message, ciphertext: &[u8]) -> Vec<u8> {
        let usm =
            UsmSecurityParams::decode(message.security_params().clone(), DecodeConfig::default())
                .unwrap()
                .value;
        let user = self
            .users
            .iter()
            .find(|u| usm.username().as_ref() == u.name.as_bytes())
            .unwrap();
        let request = user
            .privacy
            .decrypt(ciphertext, BOOTS, TIME, usm.priv_params())
            .ok()
            .and_then(|plain| ScopedPdu::decode(&mut Decoder::new(plain)).ok());
        // A request of a wrong privacy password does not decrypt.
        let Some(request) = request else {
            return report(message, Some(user), 0, report_oids::decryption_errors());
        };
        let id = request.pdu.request_id();
        let mut scoped = match user.answer {
            Answer::Objects => scoped_answer(&request),
            Answer::TooBig => {
                let pdu = ResponsePdu::too_big(Version::V3, id, Vec::new()).unwrap();
                ScopedPdu::new(support::ENGINE_ID, Vec::new(), pdu)
                    .encode_to_bytes()
                    .unwrap()
                    .to_vec()
            }
            Answer::Late => {
                return report(message, Some(user), id, report_oids::not_in_time_windows());
            }
        };
        let pad = 8 - scoped.len() % 8;
        scoped.extend(std::iter::repeat_n(0, pad));
        let (encrypted, salt) = user
            .privacy
            .encrypt_des_family(&scoped, &self.salts)
            .unwrap();
        let params = UsmSecurityParams::new(
            support::ENGINE_ID,
            BOOTS,
            TIME,
            user.name.as_bytes().to_vec(),
        )
        .unwrap()
        .with_auth_placeholder(user.auth.mac_len())
        .unwrap()
        .with_priv_params(salt)
        .unwrap();
        let mut encoded = V3Message::new_with_opaque_encrypted_scoped_pdu(
            global(message.msg_id(), SecurityLevel::AuthPriv),
            params.encode().unwrap(),
            encrypted,
        )
        .unwrap()
        .encode()
        .unwrap()
        .to_vec();
        let (offset, length) = UsmSecurityParams::find_auth_params_offset(&encoded).unwrap();
        authenticate_message(&user.auth, &mut encoded, offset, length).unwrap();
        encoded
    }
}

fn global(msg_id: i32, level: SecurityLevel) -> MsgGlobalData {
    MsgGlobalData::new(
        msg_id,
        MessageSize::new(65_507).unwrap(),
        MsgFlags::new(level, false),
    )
    .unwrap()
}

/// A report of the counter. To a user it is authenticated with the user's key, since async-snmp
/// drops an unauthenticated reply on an authenticated session; an agent authenticates the report
/// of a request out of its time window, while one of a failed decryption it may not. To an
/// engine discovery it is not. Either tells the client the engine, its boots, and its time.
fn report(message: &V3Message, user: Option<&User>, request_id: i32, counter: Oid) -> Vec<u8> {
    let counted = VarBind::new(counter, Value::Counter32(1));
    let report = ScopedPdu::new(
        support::ENGINE_ID,
        Vec::new(),
        ResponsePdu::report(request_id, vec![counted]).unwrap(),
    );
    let name = user.map_or(Vec::new(), |u| u.name.as_bytes().to_vec());
    let mut params = UsmSecurityParams::new(support::ENGINE_ID, BOOTS, TIME, name).unwrap();
    let level = match user {
        Some(user) => {
            params = params.with_auth_placeholder(user.auth.mac_len()).unwrap();
            SecurityLevel::AuthNoPriv
        }
        None => SecurityLevel::NoAuthNoPriv,
    };
    let mut encoded = V3Message::new(
        global(message.msg_id(), level),
        params.encode().unwrap(),
        report,
    )
    .unwrap()
    .encode()
    .unwrap()
    .to_vec();
    if let Some(user) = user {
        let (offset, length) = UsmSecurityParams::find_auth_params_offset(&encoded).unwrap();
        authenticate_message(&user.auth, &mut encoded, offset, length).unwrap();
    }
    encoded
}

/// The encoded scoped PDU of the answer. A Get gets a sysDescr of the length that makes it a
/// multiple of 8 octets long, so that the padding adds a whole block.
fn scoped_answer(request: &ScopedPdu) -> Vec<u8> {
    let id = request.pdu.request_id();
    let encode = |bindings: Vec<VarBind>| {
        let pdu = ResponsePdu::success(Version::V3, id, bindings).unwrap();
        ScopedPdu::new(support::ENGINE_ID, Vec::new(), pdu)
            .encode_to_bytes()
            .unwrap()
            .to_vec()
    };
    let asked: Vec<Oid> = request
        .pdu
        .varbinds()
        .iter()
        .map(|b| b.oid.clone())
        .collect();
    if request.pdu.pdu_type() != PduType::GetRequest {
        return encode(
            asked
                .into_iter()
                .map(|o| VarBind::new(o, Value::EndOfMibView))
                .collect(),
        );
    }
    (8..16)
        .map(|length| {
            encode(
                asked
                    .iter()
                    .map(|o| VarBind::new(o.clone(), get(o, length)))
                    .collect(),
            )
        })
        .find(|scoped| scoped.len() % 8 == 0)
        .unwrap()
}

fn get(oid: &Oid, descr_length: usize) -> Value {
    match oid.arcs() {
        a if a == SYS_DESCR => Value::OctetString(vec![b'd'; descr_length].into()),
        a if a == SYS_NAME => Value::OctetString(b"padded".to_vec().into()),
        _ => Value::NoSuchObject,
    }
}

fn start() -> SocketAddr {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(20)))
        .unwrap();
    let address = socket.local_addr().unwrap();
    std::thread::spawn(move || {
        let responder = Responder::new();
        let mut buffer = vec![0; 65_535];
        while let Ok((length, peer)) = socket.recv_from(&mut buffer) {
            socket
                .send_to(&responder.answer(&buffer[..length]), peer)
                .unwrap();
        }
    });
    address
}

fn systems(batch: &Batch) -> Vec<System> {
    batch
        .observations
        .iter()
        .filter(|o| o.kind == Some(Kind::of("inventory.system", 1)))
        .map(|o| System::decode(o.payload.as_slice()).unwrap())
        .collect()
}

/// What a client of async-snmp with the decode configuration reads of the responder's sysDescr as
/// the user, with its cipher: the value, or the error of the request. The responder answers the
/// Get with a scoped PDU that the padding follows as a whole block.
fn descr_read_with(
    address: SocketAddr,
    user: &str,
    cipher: PrivProtocol,
    config: DecodeConfig,
) -> Result<Value, String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let usm = UsmConfig::new(user.to_owned())
            .auth_priv(
                AuthProtocol::Md5,
                support::AUTH_PASSWORD,
                cipher,
                support::PRIV_PASSWORD,
            )
            .unwrap();
        let client = Client::builder(address, usm)
            .request_timeout(Duration::from_secs(2))
            .retry(Retry::none())
            .decode_config(config)
            .des_salt_state(DesSaltState::install(|_| Ok::<(), Infallible>(())).unwrap())
            .connect()
            .await
            .unwrap();
        let response = client.get(&Oid::from_slice(&SYS_DESCR)).await;
        response
            .map(|r| r.varbinds[0].value.clone())
            .map_err(|e| e.to_string())
    })
}

// Verifies: API-proto-snmp-on-the-release Q-3
#[test]
fn des_and_3des_answers_padded_with_a_whole_block_are_read_into_observations() {
    let address = start();
    let state = tempfile::tempdir().unwrap();
    let mut settings = adapter_snmp::Settings::new(state.path().to_path_buf());
    settings.port = address.port();
    settings.timeout = Duration::from_secs(2);
    let snmp = adapter_snmp::Snmp::open(settings).unwrap();
    let collector = collector::Collector::new("test-collector", snmp, Rates::default());
    let job = Job {
        run: "run-1".into(),
        scope: "lab".into(),
        target: "127.0.0.1".into(),
        hop: 0,
    };
    for (user, cipher, privacy) in [
        ("md5-des", Cipher::Des, PrivProtocol::Des),
        ("md5-3des", Cipher::TripleDes, PrivProtocol::Des3),
    ] {
        // The answer needs the leniency: the default decoding reads it, the strict one refuses it.
        let lenient = descr_read_with(address, user, privacy, DecodeConfig::DEFAULT);
        assert!(
            matches!(&lenient, Ok(Value::OctetString(d)) if d.iter().all(|b| *b == b'd')),
            "{user}: {lenient:?}"
        );
        let strict = descr_read_with(address, user, privacy, DecodeConfig::STRICT);
        // It ends as a timeout that names the rejected answer and its eight octets of padding.
        assert!(
            strict
                .as_ref()
                .is_err_and(|e| e.starts_with("timeout") && e.contains("8 unconsumed bytes")),
            "{user}: {strict:?}"
        );
        let credential = support::user_with(user, Digest::Md5, cipher, support::AUTH_PASSWORD);
        let batch = collector.dispatch(&job, &[credential]);
        let [system] = systems(&batch)
            .try_into()
            .unwrap_or_else(|_| panic!("{user}: {batch:?}"));
        assert_eq!(system.name, "padded", "{user}");
        assert!(
            !system.description.is_empty() && system.description.bytes().all(|b| b == b'd'),
            "{user}: {system:?}"
        );
        // The failure list is the empty one of a query without a failure: exactly one failure
        // observation, `answered` set, step empty.
        let [failure] = batch
            .observations
            .iter()
            .filter(|o| o.kind == Some(Kind::of("collect.failure", 1)))
            .map(|o| Failure::decode(o.payload.as_slice()).unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap_or_else(|_| panic!("{user}: {batch:?}"));
        assert!(failure.answered, "{user}: {failure:?}");
        assert!(failure.step.is_empty(), "{user}: {failure:?}");
    }
}

/// The secrets of the tests, and the wrong password of a refused credential.
const SECRETS: [&str; 3] = [
    support::AUTH_PASSWORD,
    support::PRIV_PASSWORD,
    "wrong-password",
];

// Verifies: Q-1
#[test]
fn a_refused_credential_an_error_status_and_a_report_name_no_secret_in_their_reasons() {
    let address = start();
    let state = tempfile::tempdir().unwrap();
    let mut settings = adapter_snmp::Settings::new(state.path().to_path_buf());
    settings.port = address.port();
    settings.timeout = Duration::from_secs(2);
    let snmp = adapter_snmp::Snmp::open(settings).unwrap();
    let collector = collector::Collector::new("test-collector", snmp, Rates::default());
    let job = Job {
        run: "run-1".into(),
        scope: "lab".into(),
        target: "127.0.0.1".into(),
        hop: 0,
    };
    let credentials = [
        Credential::User {
            name: "md5-des".into(),
            security: Security::AuthPriv(
                Auth {
                    digest: Digest::Md5,
                    password: Secret::new(support::AUTH_PASSWORD),
                },
                Privacy {
                    cipher: Cipher::Des,
                    password: Secret::new("wrong-password"),
                },
            ),
        },
        support::user_with(
            "md5-des-too-big",
            Digest::Md5,
            Cipher::Des,
            support::AUTH_PASSWORD,
        ),
        support::user_with(
            "md5-des-late",
            Digest::Md5,
            Cipher::Des,
            support::AUTH_PASSWORD,
        ),
    ];
    let batch = collector.dispatch(&job, &credentials);
    let [failure] = batch.observations.as_slice() else {
        panic!("{batch:?}");
    };
    assert_eq!(failure.kind, Some(Kind::of("collect.failure", 1)));
    let reason = Failure::decode(failure.payload.as_slice()).unwrap().reason;
    for part in [
        "credential 1: the device refused the credentials: decryption failed",
        "credential 2: the device answered with the error",
        "credential 3: the request failed: ",
    ] {
        assert!(reason.contains(part), "{part}: {reason}");
    }
    let shown = format!("{batch:?}");
    let encoded = batch.encode_to_vec();
    for secret in SECRETS {
        assert!(!shown.contains(secret), "{secret}: {shown}");
        assert!(
            !encoded
                .windows(secret.len())
                .any(|w| w == secret.as_bytes()),
            "{secret}"
        );
    }
}
