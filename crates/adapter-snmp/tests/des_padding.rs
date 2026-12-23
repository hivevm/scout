//! A device that pads its DES and 3DES answers as pysnmp does: with `8 - len % 8` octets, so a
//! scoped PDU whose length is a multiple of 8 gets a whole block of 8.
//!
//! RFC 3414 §8.1.1.2 pads "as necessary" and the BER length of the scoped PDU marks its end, so
//! such an answer is valid. async-snmp 0.18.1 accepts at most 7 octets and drops it; IMEdge's copy,
//! which the root Cargo.toml patches in, accepts 8 (API-snmp-through-proto-snmp). The agent of
//! async-snmp never pads so, so this responder does, on the public interface of async-snmp.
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
    AuthProtocol, DecodeConfig, MessageSize, Oid, PduType, PrivProtocol, ResponsePdu,
    SecurityLevel, Value, VarBind, Version,
};
use collector::Rates;
use core_app::ScanDispatch;
use core_model::schema::inventory::system::v1::System;
use core_model::{Batch, Cipher, Digest, Job, Kind};
use prost::Message;

const BOOTS: u32 = 1;
const TIME: u32 = 1_000;
const SYS_DESCR: [u32; 9] = [1, 3, 6, 1, 2, 1, 1, 1, 0];
const SYS_NAME: [u32; 9] = [1, 3, 6, 1, 2, 1, 1, 5, 0];

/// A user of the responder, with its keys localized to the responder's engine.
struct User {
    name: &'static str,
    auth: LocalizedKey,
    privacy: PrivKey,
}

/// The responder: it answers an engine discovery with a report, a Get of the system group with a
/// response whose scoped PDU is a multiple of 8 octets long, and every GetBulk with the end of
/// the view. It pads each encrypted answer with `8 - len % 8` octets.
struct Responder {
    users: Vec<User>,
    salts: DesSaltState,
}

impl Responder {
    fn new() -> Self {
        let user = |name, cipher| User {
            name,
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
                user("md5-des", PrivProtocol::Des),
                user("md5-3des", PrivProtocol::Des3),
            ],
            salts: DesSaltState::install(|_| Ok::<(), Infallible>(())).unwrap(),
        }
    }

    fn answer(&self, datagram: &[u8]) -> Vec<u8> {
        let message = V3Message::decode(datagram.to_vec().into(), DecodeConfig::default())
            .unwrap()
            .value;
        match message.data() {
            V3MessageData::Plaintext(scoped) => discovery_report(&message, scoped),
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
        let plain = user
            .privacy
            .decrypt(ciphertext, BOOTS, TIME, usm.priv_params())
            .unwrap();
        let request = ScopedPdu::decode(&mut Decoder::new(plain)).unwrap();
        let mut scoped = scoped_answer(&request);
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

/// The report that tells the client the engine, its boots, and its time.
fn discovery_report(message: &V3Message, scoped: &ScopedPdu) -> Vec<u8> {
    let unknown = VarBind::new(report_oids::unknown_engine_ids(), Value::Counter32(1));
    let report = ScopedPdu::new(
        support::ENGINE_ID,
        Vec::new(),
        ResponsePdu::report(scoped.pdu.request_id(), vec![unknown]).unwrap(),
    );
    let params = UsmSecurityParams::new(support::ENGINE_ID, BOOTS, TIME, Vec::new()).unwrap();
    V3Message::new(
        global(message.msg_id(), SecurityLevel::NoAuthNoPriv),
        params.encode().unwrap(),
        report,
    )
    .unwrap()
    .encode()
    .unwrap()
    .to_vec()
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

// Verifies: API-snmp-through-proto-snmp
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
    for (user, cipher) in [("md5-des", Cipher::Des), ("md5-3des", Cipher::TripleDes)] {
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
        assert!(
            batch
                .observations
                .iter()
                .all(|o| o.kind != Some(Kind::of("collect.failure", 1))),
            "{user}: {batch:?}"
        );
    }
}
