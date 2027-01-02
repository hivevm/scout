//! SNMP agents for the tests of other crates: each answers SNMPv2c Get, GetNext, and GetBulk for
//! the objects it is given, on a UDP socket of its own, in a thread of the caller's process.
//!
//! It is how a crate other than this one reaches an SNMP agent (API-proto-snmp-on-the-release §1).
//! It
//! is written on the standard library alone, since this crate may take async-snmp only for its own
//! tests (§4). It answers no SNMPv1 or SNMPv3 message, and no Set; it keeps the objects as given.
//! Its encoding is the BER of X.690 that RFC 3416 asks of a message of SNMPv2c.

use std::collections::BTreeMap;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::ops::Bound;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

/// The objects a device serves, read from their MIBs. They are the simulator's own and not the
/// adapter's, so that a wrong identifier of the adapter fails the tests that query the simulator.
mod oid {
    /// SNMPv2-MIB, RFC 3418: `sysDescr.0`, `sysObjectID.0`, `sysUpTime.0`, `sysName.0`, and
    /// `sysServices.0` of the system group `1.3.6.1.2.1.1`.
    pub const SYS_DESCR: &[u32] = &[1, 3, 6, 1, 2, 1, 1, 1, 0];
    pub const SYS_OBJECT_ID: &[u32] = &[1, 3, 6, 1, 2, 1, 1, 2, 0];
    pub const SYS_UP_TIME: &[u32] = &[1, 3, 6, 1, 2, 1, 1, 3, 0];
    pub const SYS_NAME: &[u32] = &[1, 3, 6, 1, 2, 1, 1, 5, 0];
    pub const SYS_SERVICES: &[u32] = &[1, 3, 6, 1, 2, 1, 1, 7, 0];

    /// SNMP-FRAMEWORK-MIB, RFC 3411: `snmpEngineID.0`.
    pub const SNMP_ENGINE_ID: &[u32] = &[1, 3, 6, 1, 6, 3, 10, 2, 1, 1, 0];

    /// IF-MIB, RFC 2863: `ifDescr` and `ifType` of `ifEntry` `1.3.6.1.2.1.2.2.1`, and `ifName` of
    /// `ifXEntry` `1.3.6.1.2.1.31.1.1.1`.
    pub const IF_DESCR: &[u32] = &[1, 3, 6, 1, 2, 1, 2, 2, 1, 2];
    pub const IF_TYPE: &[u32] = &[1, 3, 6, 1, 2, 1, 2, 2, 1, 3];
    pub const IF_NAME: &[u32] = &[1, 3, 6, 1, 2, 1, 31, 1, 1, 1, 1];

    /// LLDP-MIB of IEEE 802.1AB-2005, `lldpMIB` `1.0.8802.1.1.2`: columns of `lldpLocPortEntry`
    /// `1.0.8802.1.1.2.1.3.7.1`, of `lldpRemEntry` `1.0.8802.1.1.2.1.4.1.1`, and of
    /// `lldpRemManAddrEntry` `1.0.8802.1.1.2.1.4.2.1`.
    pub const LLDP_LOC_PORT_ID_SUBTYPE: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 3, 7, 1, 2];
    pub const LLDP_LOC_PORT_ID: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 3, 7, 1, 3];
    pub const LLDP_REM_CHASSIS_ID_SUBTYPE: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 4, 1, 1, 4];
    pub const LLDP_REM_CHASSIS_ID: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 4, 1, 1, 5];
    pub const LLDP_REM_PORT_ID_SUBTYPE: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 4, 1, 1, 6];
    pub const LLDP_REM_PORT_ID: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 4, 1, 1, 7];
    pub const LLDP_REM_SYS_NAME: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 4, 1, 1, 9];
    pub const LLDP_REM_MAN_ADDR_IF_SUBTYPE: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 4, 2, 1, 3];

    /// BRIDGE-MIB, RFC 4188, `dot1dBridge` `{ mib-2 17 }`: `dot1dBasePortIfIndex` of
    /// `dot1dBasePortEntry` `1.3.6.1.2.1.17.1.4.1`, and `dot1dTpFdbPort` and `dot1dTpFdbStatus` of
    /// `dot1dTpFdbEntry` `1.3.6.1.2.1.17.4.3.1`.
    pub const DOT1D_BASE_PORT_IF_INDEX: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 1, 4, 1, 2];
    pub const DOT1D_TP_FDB_PORT: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 4, 3, 1, 2];
    pub const DOT1D_TP_FDB_STATUS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 4, 3, 1, 3];
    /// `learned(3)` of `dot1dTpFdbStatus` and of `dot1qTpFdbStatus`.
    pub const FDB_LEARNED: i64 = 3;
    /// `self(4)` of `dot1dTpFdbStatus`.
    pub const FDB_SELF: i64 = 4;

    /// Q-BRIDGE-MIB, RFC 4363, `qBridgeMIB` `{ dot1dBridge 7 }`: `dot1qTpFdbPort` and
    /// `dot1qTpFdbStatus` of `dot1qTpFdbEntry` `1.3.6.1.2.1.17.7.1.2.2.1`, and `dot1qVlanFdbId` of
    /// `dot1qVlanCurrentEntry` `1.3.6.1.2.1.17.7.1.4.2.1`.
    pub const DOT1Q_TP_FDB_PORT: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 2, 2, 1, 2];
    pub const DOT1Q_TP_FDB_STATUS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 2, 2, 1, 3];
    pub const DOT1Q_VLAN_FDB_ID: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1, 3];
    /// `dot1qVlanStatus` of `dot1qVlanCurrentEntry`, and `dot1qVlanStaticName` of
    /// `dot1qVlanStaticEntry` `1.3.6.1.2.1.17.7.1.4.3.1`, indexed by `dot1qVlanIndex`.
    pub const DOT1Q_VLAN_STATUS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1, 6];
    pub const DOT1Q_VLAN_STATIC_NAME: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 3, 1, 1];
    /// The `PortList` columns `dot1qVlanCurrentEgressPorts` and `dot1qVlanCurrentUntaggedPorts`
    /// of `dot1qVlanCurrentEntry`, and `dot1qVlanStaticEgressPorts` and
    /// `dot1qVlanStaticUntaggedPorts` of `dot1qVlanStaticEntry`.
    pub const DOT1Q_VLAN_CURRENT_EGRESS_PORTS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1, 4];
    pub const DOT1Q_VLAN_CURRENT_UNTAGGED_PORTS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1, 5];
    pub const DOT1Q_VLAN_STATIC_EGRESS_PORTS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 3, 1, 2];
    pub const DOT1Q_VLAN_STATIC_UNTAGGED_PORTS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 3, 1, 4];
    /// `dot1qPvid` of `dot1qPortVlanEntry` `1.3.6.1.2.1.17.7.1.4.5.1`, indexed by `dot1dBasePort`.
    pub const DOT1Q_PVID: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 5, 1, 1];

    /// BRIDGE-MIB, RFC 4188, `dot1dStp` `{ dot1dBridge 2 }` `1.3.6.1.2.1.17.2`: the scalars
    /// `dot1dStpPriority` `{ dot1dStp 2 }`, `dot1dStpDesignatedRoot` `{ dot1dStp 5 }`,
    /// `dot1dStpRootCost` `{ dot1dStp 6 }`, and `dot1dStpRootPort` `{ dot1dStp 7 }`; and
    /// `dot1dStpPortState` of `dot1dStpPortEntry` `1.3.6.1.2.1.17.2.15.1`, indexed by
    /// `dot1dStpPort`. RSTP-MIB, RFC 4318: the scalar `dot1dStpVersion` `{ dot1dStp 16 }`.
    pub const DOT1D_STP_PRIORITY: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2, 2, 0];
    pub const DOT1D_STP_DESIGNATED_ROOT: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2, 5, 0];
    pub const DOT1D_STP_ROOT_COST: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2, 6, 0];
    pub const DOT1D_STP_ROOT_PORT: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2, 7, 0];
    pub const DOT1D_STP_PORT_STATE: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2, 15, 1, 3];
    pub const DOT1D_STP_VERSION: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2, 16, 0];

    /// IEEE8023-LAG-MIB, `lagMIB` `1.2.840.10006.300.43`: `dot3adAggPortPartnerOperSystemID` and
    /// `dot3adAggPortAttachedAggID` of `dot3adAggPortEntry` `1.2.840.10006.300.43.1.2.1.1`,
    /// indexed by `dot3adAggPortIndex`.
    pub const DOT3AD_AGG_PORT_PARTNER_OPER_SYSTEM_ID: &[u32] =
        &[1, 2, 840, 10_006, 300, 43, 1, 2, 1, 1, 9];
    pub const DOT3AD_AGG_PORT_ATTACHED_AGG_ID: &[u32] =
        &[1, 2, 840, 10_006, 300, 43, 1, 2, 1, 1, 13];
    /// IF-MIB, RFC 2863: `ifStackStatus` of `ifStackEntry` `1.3.6.1.2.1.31.1.2.1`, indexed by
    /// `ifStackHigherLayer` and `ifStackLowerLayer`, with `active(1)` of `RowStatus`.
    pub const IF_STACK_STATUS: &[u32] = &[1, 3, 6, 1, 2, 1, 31, 1, 2, 1, 3];
    pub const ROW_ACTIVE: i64 = 1;
    /// `ieee8023adLag(161)` of IANA's `IANAifType`.
    pub const IF_TYPE_IEEE8023AD_LAG: i64 = 161;

    /// IP-MIB, RFC 4293, `ip` `{ mib-2 4 }`: `ipNetToPhysicalPhysAddress` and
    /// `ipNetToPhysicalType` of `ipNetToPhysicalEntry` `1.3.6.1.2.1.4.35.1`, and
    /// `ipNetToMediaPhysAddress` and `ipNetToMediaType` of `ipNetToMediaEntry`
    /// `1.3.6.1.2.1.4.22.1`.
    pub const IP_NET_TO_PHYSICAL_PHYS_ADDRESS: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 35, 1, 4];
    pub const IP_NET_TO_PHYSICAL_TYPE: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 35, 1, 6];
    pub const IP_NET_TO_MEDIA_PHYS_ADDRESS: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 22, 1, 2];
    pub const IP_NET_TO_MEDIA_TYPE: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 22, 1, 4];
    /// `dynamic(3)` of `ipNetToPhysicalType` and of `ipNetToMediaType`.
    pub const NET_TO_DYNAMIC: i64 = 3;
    /// `ipv4(1)` and `ipv6(2)` of `InetAddressType`, RFC 4001.
    pub const INET_IPV4: u32 = 1;
    pub const INET_IPV6: u32 = 2;

    /// `networkAddress(5)` of `LldpChassisIdSubtype`.
    pub const CHASSIS_NETWORK_ADDRESS: i64 = 5;
    /// `interfaceName(5)` of `LldpPortIdSubtype`.
    pub const PORT_INTERFACE_NAME: i64 = 5;
    /// `ipV4(1)` of IANA's `AddressFamilyNumbers`.
    pub const FAMILY_IPV4: u32 = 1;
}

/// A value an agent serves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// An INTEGER.
    Integer(i64),
    /// An OCTET STRING.
    Octets(Vec<u8>),
    /// An OBJECT IDENTIFIER.
    Oid(Vec<u32>),
    /// A Gauge32.
    Gauge32(u32),
    /// A TimeTicks.
    TimeTicks(u32),
}

impl Value {
    /// The text as an OCTET STRING.
    #[must_use]
    pub fn text(text: &str) -> Self {
        Self::Octets(text.as_bytes().to_vec())
    }
}

/// The objects an agent serves, by their identifier.
pub type Objects = BTreeMap<Vec<u32>, Value>;

/// An agent in a thread of its own. It stops when it is dropped.
pub struct Agent {
    address: SocketAddr,
    requests: Arc<AtomicUsize>,
    silent: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Agent {
    /// Starts an agent on the address, which answers the community with the objects.
    ///
    /// # Errors
    ///
    /// Fails when the address does not bind.
    pub fn start(address: SocketAddr, community: &str, objects: Objects) -> io::Result<Self> {
        let socket = UdpSocket::bind(address)?;
        socket.set_read_timeout(Some(Duration::from_millis(20)))?;
        let address = socket.local_addr()?;
        let requests = Arc::new(AtomicUsize::new(0));
        let silent = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let serving = Serving {
            socket,
            community: community.as_bytes().to_vec(),
            objects,
            requests: requests.clone(),
            silent: silent.clone(),
            stop: stop.clone(),
        };
        let thread = std::thread::spawn(move || serving.serve());
        Ok(Self {
            address,
            requests,
            silent,
            stop,
            thread: Some(thread),
        })
    }

    /// The address and port it answers on.
    #[must_use]
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// How many messages it received, answered or not.
    #[must_use]
    pub fn requests(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
    }

    /// Whether it leaves every message unanswered from now on.
    pub fn set_silent(&self, silent: bool) {
        self.silent.store(silent, Ordering::SeqCst);
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Serving {
    socket: UdpSocket,
    community: Vec<u8>,
    objects: Objects,
    requests: Arc<AtomicUsize>,
    silent: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
}

impl Serving {
    fn serve(&self) {
        let mut buffer = [0u8; 65_535];
        while !self.stop.load(Ordering::SeqCst) {
            let Ok((size, from)) = self.socket.recv_from(&mut buffer) else {
                continue;
            };
            self.requests.fetch_add(1, Ordering::SeqCst);
            if self.silent.load(Ordering::SeqCst) {
                continue;
            }
            if let Some(answer) = respond(&self.community, &self.objects, &buffer[..size]) {
                let _ = self.socket.send_to(&answer, from);
            }
        }
    }
}

/// The response of an agent that answers the community with the objects to a message, or `None`
/// for one it does not answer. It is how a server of many agents on sockets of its own, such as
/// the simulator binary of the load test, answers as an [`Agent`] does.
#[must_use]
pub fn respond(community: &[u8], objects: &Objects, message: &[u8]) -> Option<Vec<u8>> {
    Lookup(objects).answer(community, message)
}

/// The objects of one agent, as a message reads them.
struct Lookup<'a>(&'a Objects);

impl Lookup<'_> {
    fn answer(&self, own: &[u8], message: &[u8]) -> Option<Vec<u8>> {
        let (tag, body, _) = tlv(message)?;
        if tag != SEQUENCE {
            return None;
        }
        let (version, rest) = integer(body)?;
        let (tag, community, rest) = tlv(rest)?;
        if version != 1 || tag != OCTET_STRING || community != own {
            return None;
        }
        let (pdu, body, _) = tlv(rest)?;
        let (request_id, rest) = integer(body)?;
        let (first, rest) = integer(rest)?;
        let (second, rest) = integer(rest)?;
        let (tag, mut list, _) = tlv(rest)?;
        if tag != SEQUENCE {
            return None;
        }
        let mut oids = Vec::new();
        while !list.is_empty() {
            let (_, binding, rest) = tlv(list)?;
            let (tag, oid, _) = tlv(binding)?;
            if tag != OBJECT_IDENTIFIER {
                return None;
            }
            oids.push(decode_oid(oid)?);
            list = rest;
        }
        let bindings = match pdu {
            GET => oids.iter().map(|oid| self.get(oid)).collect(),
            GET_NEXT => oids.iter().map(|oid| self.next(oid)).collect(),
            GET_BULK => self.bulk(&oids, first, second),
            _ => return None,
        };
        Some(response(own, request_id, &bindings))
    }

    fn get(&self, oid: &[u32]) -> (Vec<u32>, Answer) {
        let answer = self
            .0
            .get(oid)
            .map_or(Answer::NoSuchObject, |v| Answer::Value(v.clone()));
        (oid.to_vec(), answer)
    }

    fn next(&self, oid: &[u32]) -> (Vec<u32>, Answer) {
        self.0
            .range::<[u32], _>((Bound::Excluded(oid), Bound::Unbounded))
            .next()
            .map_or((oid.to_vec(), Answer::EndOfMibView), |(next, value)| {
                (next.clone(), Answer::Value(value.clone()))
            })
    }

    /// GetBulk of RFC 3416 §4.2.3: the non-repeaters once, then the repeaters row by row.
    fn bulk(&self, oids: &[Vec<u32>], non_repeaters: i64, repetitions: i64) -> Vec<Binding> {
        let split = usize::try_from(non_repeaters.max(0))
            .unwrap_or(0)
            .min(oids.len());
        let repetitions = usize::try_from(repetitions.max(0)).unwrap_or(0).min(100);
        let mut bindings: Vec<Binding> = oids[..split].iter().map(|o| self.next(o)).collect();
        let mut last: Vec<Vec<u32>> = oids[split..].to_vec();
        for _ in 0..repetitions {
            for oid in &mut last {
                let (next, answer) = self.next(oid);
                oid.clone_from(&next);
                bindings.push((next, answer));
            }
        }
        bindings
    }
}

type Binding = (Vec<u32>, Answer);

#[derive(Clone)]
enum Answer {
    Value(Value),
    NoSuchObject,
    EndOfMibView,
}

const INTEGER: u8 = 0x02;
const OCTET_STRING: u8 = 0x04;
const OBJECT_IDENTIFIER: u8 = 0x06;
const SEQUENCE: u8 = 0x30;
const GAUGE32: u8 = 0x42;
const TIME_TICKS: u8 = 0x43;
const NO_SUCH_OBJECT: u8 = 0x80;
const END_OF_MIB_VIEW: u8 = 0x82;
const GET: u8 = 0xa0;
const GET_NEXT: u8 = 0xa1;
const RESPONSE: u8 = 0xa2;
const GET_BULK: u8 = 0xa5;

/// The tag, the contents, and what follows of the first element.
fn tlv(bytes: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&tag, rest) = bytes.split_first()?;
    let (&first, rest) = rest.split_first()?;
    let (length, rest) = if first < 0x80 {
        (usize::from(first), rest)
    } else {
        let count = usize::from(first & 0x7f);
        if count == 0 || count > 4 || rest.len() < count {
            return None;
        }
        let length = rest[..count]
            .iter()
            .fold(0usize, |n, &b| (n << 8) | usize::from(b));
        (length, &rest[count..])
    };
    (rest.len() >= length).then(|| (tag, &rest[..length], &rest[length..]))
}

fn integer(bytes: &[u8]) -> Option<(i64, &[u8])> {
    let (tag, contents, rest) = tlv(bytes)?;
    if tag != INTEGER || contents.is_empty() || contents.len() > 8 {
        return None;
    }
    let negative = contents[0] & 0x80 != 0;
    let start: i64 = if negative { -1 } else { 0 };
    let value = contents.iter().fold(start, |n, &b| (n << 8) | i64::from(b));
    Some((value, rest))
}

fn decode_oid(bytes: &[u8]) -> Option<Vec<u32>> {
    let mut arcs = Vec::new();
    let mut value: u32 = 0;
    for &b in bytes {
        value = value.checked_mul(128)? | u32::from(b & 0x7f);
        if b & 0x80 == 0 {
            if arcs.is_empty() {
                let first = (value / 40).min(2);
                arcs.push(first);
                arcs.push(value - first * 40);
            } else {
                arcs.push(value);
            }
            value = 0;
        }
    }
    Some(arcs)
}

fn encode(tag: u8, contents: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    let length = contents.len();
    if length < 0x80 {
        out.push(u8::try_from(length).unwrap_or(0));
    } else {
        let bytes = length.to_be_bytes();
        let skip = bytes.iter().take_while(|&&b| b == 0).count();
        out.push(0x80 | u8::try_from(bytes.len() - skip).unwrap_or(0));
        out.extend_from_slice(&bytes[skip..]);
    }
    out.extend_from_slice(contents);
    out
}

fn encode_integer(tag: u8, value: i64) -> Vec<u8> {
    let bytes = value.to_be_bytes();
    let mut start = 0;
    while start < 7
        && ((bytes[start] == 0 && bytes[start + 1] & 0x80 == 0)
            || (bytes[start] == 0xff && bytes[start + 1] & 0x80 != 0))
    {
        start += 1;
    }
    encode(tag, &bytes[start..])
}

/// An unsigned value of an application type: its octets, with a leading zero where the first has
/// its high bit set.
fn encode_unsigned(tag: u8, value: u32) -> Vec<u8> {
    encode_integer(tag, i64::from(value))
}

fn encode_oid(arcs: &[u32]) -> Vec<u8> {
    let mut contents = Vec::new();
    let mut push = |mut value: u32| {
        let mut groups = vec![u8::try_from(value & 0x7f).unwrap_or(0)];
        value >>= 7;
        while value > 0 {
            groups.push(0x80 | u8::try_from(value & 0x7f).unwrap_or(0));
            value >>= 7;
        }
        contents.extend(groups.iter().rev());
    };
    match arcs {
        [first, second, rest @ ..] => {
            push(first * 40 + second);
            rest.iter().for_each(|&arc| push(arc));
        }
        [first] => push(first * 40),
        [] => {}
    }
    encode(OBJECT_IDENTIFIER, &contents)
}

fn encode_value(answer: &Answer) -> Vec<u8> {
    match answer {
        Answer::Value(Value::Integer(n)) => encode_integer(INTEGER, *n),
        Answer::Value(Value::Octets(bytes)) => encode(OCTET_STRING, bytes),
        Answer::Value(Value::Oid(arcs)) => encode_oid(arcs),
        Answer::Value(Value::Gauge32(n)) => encode_unsigned(GAUGE32, *n),
        Answer::Value(Value::TimeTicks(n)) => encode_unsigned(TIME_TICKS, *n),
        Answer::NoSuchObject => encode(NO_SUCH_OBJECT, &[]),
        Answer::EndOfMibView => encode(END_OF_MIB_VIEW, &[]),
    }
}

fn response(community: &[u8], request_id: i64, bindings: &[Binding]) -> Vec<u8> {
    let list: Vec<u8> = bindings
        .iter()
        .flat_map(|(oid, answer)| {
            let mut binding = encode_oid(oid);
            binding.extend(encode_value(answer));
            encode(SEQUENCE, &binding)
        })
        .collect();
    let mut pdu = encode_integer(INTEGER, request_id);
    pdu.extend(encode_integer(INTEGER, 0));
    pdu.extend(encode_integer(INTEGER, 0));
    pdu.extend(encode(SEQUENCE, &list));
    let mut message = encode_integer(INTEGER, 1);
    message.extend(encode(OCTET_STRING, community));
    message.extend(encode(RESPONSE, &pdu));
    encode(SEQUENCE, &message)
}

/// A device the agents of a test simulate: its system group, its engine ID, its interfaces, and
/// the neighbours it reports by LLDP.
#[derive(Clone, Debug, Default)]
pub struct Device {
    /// `sysName`.
    pub name: String,
    /// `snmpEngineID`, which names the device as a strong identifier.
    pub engine_id: Vec<u8>,
    /// The interfaces, each by its index and name; an LLDP local port of the same number takes
    /// its name.
    pub interfaces: Vec<(u32, String)>,
    /// The neighbours it reports by LLDP.
    pub neighbours: Vec<Neighbour>,
}

/// A neighbour a device reports by LLDP.
#[derive(Clone, Debug)]
pub struct Neighbour {
    /// The local port it was seen at, by its number, which is an interface's index.
    pub local_port: u32,
    /// The name of the neighbour's port.
    pub port: String,
    /// The neighbour's `sysName`.
    pub name: String,
    /// The neighbour's management address.
    pub address: Ipv4Addr,
}

impl Device {
    /// The objects of the device.
    #[must_use]
    pub fn objects(&self) -> Objects {
        let mut objects = Objects::new();
        objects.insert(oid::SYS_DESCR.to_vec(), Value::text("Simulated switch"));
        objects.insert(
            oid::SYS_OBJECT_ID.to_vec(),
            Value::Oid(vec![1, 3, 6, 1, 4, 1, 99_999, 1]),
        );
        objects.insert(oid::SYS_UP_TIME.to_vec(), Value::TimeTicks(100));
        objects.insert(oid::SYS_NAME.to_vec(), Value::text(&self.name));
        objects.insert(oid::SYS_SERVICES.to_vec(), Value::Integer(6));
        objects.insert(
            oid::SNMP_ENGINE_ID.to_vec(),
            Value::Octets(self.engine_id.clone()),
        );
        let column = |column: &[u32], index: &[u32]| [column, index].concat();
        for (index, name) in &self.interfaces {
            objects.insert(column(oid::IF_DESCR, &[*index]), Value::text(name));
            objects.insert(column(oid::IF_TYPE, &[*index]), Value::Integer(6));
            objects.insert(column(oid::IF_NAME, &[*index]), Value::text(name));
            objects.insert(
                column(oid::LLDP_LOC_PORT_ID_SUBTYPE, &[*index]),
                Value::Integer(oid::PORT_INTERFACE_NAME),
            );
            objects.insert(column(oid::LLDP_LOC_PORT_ID, &[*index]), Value::text(name));
        }
        for (n, neighbour) in (1u32..).zip(&self.neighbours) {
            let index = [0, neighbour.local_port, n];
            objects.insert(
                column(oid::LLDP_REM_CHASSIS_ID_SUBTYPE, &index),
                Value::Integer(oid::CHASSIS_NETWORK_ADDRESS),
            );
            let mut chassis = vec![1];
            chassis.extend(neighbour.address.octets());
            objects.insert(
                column(oid::LLDP_REM_CHASSIS_ID, &index),
                Value::Octets(chassis),
            );
            objects.insert(
                column(oid::LLDP_REM_PORT_ID_SUBTYPE, &index),
                Value::Integer(oid::PORT_INTERFACE_NAME),
            );
            objects.insert(
                column(oid::LLDP_REM_PORT_ID, &index),
                Value::text(&neighbour.port),
            );
            objects.insert(
                column(oid::LLDP_REM_SYS_NAME, &index),
                Value::text(&neighbour.name),
            );
            let mut address = index.to_vec();
            address.extend([oid::FAMILY_IPV4, 4]);
            address.extend(neighbour.address.octets().map(u32::from));
            objects.insert(
                column(oid::LLDP_REM_MAN_ADDR_IF_SUBTYPE, &address),
                Value::Integer(2),
            );
        }
        objects
    }
}

/// The forwarding table of a bridge the agents of a test simulate, served by BRIDGE-MIB beside the
/// objects of its [`Device`].
#[derive(Clone, Debug, Default)]
pub struct Bridge {
    /// Each bridge port, with the interface index it maps to.
    pub ports: Vec<(u32, u32)>,
    /// Each MAC address the bridge learned, with the bridge port it learned it at.
    pub learned: Vec<([u8; 6], u32)>,
}

impl Bridge {
    /// The objects of the bridge: `dot1dBasePortTable` and `dot1dTpFdbTable`, indexed by the bridge
    /// port and by the six octets of the MAC address.
    #[must_use]
    pub fn objects(&self) -> Objects {
        let mut objects = Objects::new();
        for (port, interface) in &self.ports {
            objects.insert(
                [oid::DOT1D_BASE_PORT_IF_INDEX, &[*port]].concat(),
                Value::Integer(i64::from(*interface)),
            );
        }
        for (mac, port) in &self.learned {
            let index = mac.map(u32::from);
            objects.insert(
                [oid::DOT1D_TP_FDB_PORT, &index].concat(),
                Value::Integer(i64::from(*port)),
            );
            objects.insert(
                [oid::DOT1D_TP_FDB_STATUS, &index].concat(),
                Value::Integer(oid::FDB_LEARNED),
            );
        }
        objects
    }

    /// The objects of [`Bridge::objects`], and an entry of the status `self(4)` at bridge port 0
    /// for `own`, the MAC address of the bridge itself.
    #[must_use]
    pub fn objects_owning(&self, own: [u8; 6]) -> Objects {
        let mut objects = self.objects();
        let index = own.map(u32::from);
        objects.insert([oid::DOT1D_TP_FDB_PORT, &index].concat(), Value::Integer(0));
        objects.insert(
            [oid::DOT1D_TP_FDB_STATUS, &index].concat(),
            Value::Integer(oid::FDB_SELF),
        );
        objects
    }
}

/// The forwarding table of a VLAN-aware bridge the agents of a test simulate, served by
/// Q-BRIDGE-MIB beside the objects of its [`Device`], with the map of its bridge ports of
/// BRIDGE-MIB.
#[derive(Clone, Debug, Default)]
pub struct VlanBridge {
    /// Each bridge port, with the interface index it maps to.
    pub ports: Vec<(u32, u32)>,
    /// Each VLAN, by its VLAN ID, with the filtering database it uses.
    pub vlans: Vec<(u32, u32)>,
    /// Each MAC address the bridge learned, with the filtering database it learned it in and the
    /// bridge port it learned it at.
    pub learned: Vec<([u8; 6], u32, u32)>,
}

impl VlanBridge {
    /// The objects of the bridge: `dot1dBasePortTable`, indexed by the bridge port;
    /// `dot1qVlanCurrentTable`, indexed by the time mark 0 and the VLAN ID; and `dot1qTpFdbTable`,
    /// indexed by the filtering database and the six octets of the MAC address.
    #[must_use]
    pub fn objects(&self) -> Objects {
        let mut objects = Bridge {
            ports: self.ports.clone(),
            learned: Vec::new(),
        }
        .objects();
        for (vlan, database) in &self.vlans {
            objects.insert(
                [oid::DOT1Q_VLAN_FDB_ID, &[0, *vlan]].concat(),
                Value::Gauge32(*database),
            );
        }
        for (mac, database, port) in &self.learned {
            let index = [&[*database], mac.map(u32::from).as_slice()].concat();
            objects.insert(
                [oid::DOT1Q_TP_FDB_PORT, &index].concat(),
                Value::Integer(i64::from(*port)),
            );
            objects.insert(
                [oid::DOT1Q_TP_FDB_STATUS, &index].concat(),
                Value::Integer(oid::FDB_LEARNED),
            );
        }
        objects
    }
}

/// The VLANs of a bridge the agents of a test simulate, served by Q-BRIDGE-MIB beside the objects
/// of its [`Device`], and of its [`Bridge`] or [`VlanBridge`] where it has one.
#[derive(Clone, Debug, Default)]
pub struct Vlans {
    /// Each VLAN of `dot1qVlanStaticTable`, by its VLAN ID, with its name.
    pub named: Vec<(u32, String)>,
    /// Each VLAN of `dot1qVlanCurrentTable`, by its VLAN ID, with its `dot1qVlanStatus`, such as
    /// permanent(2).
    pub current: Vec<(u32, i64)>,
}

impl Vlans {
    /// The objects of the tables: `dot1qVlanStaticName`, indexed by the VLAN ID; and
    /// `dot1qVlanStatus`, indexed by the time mark 0 and the VLAN ID.
    #[must_use]
    pub fn objects(&self) -> Objects {
        let mut objects = Objects::new();
        for (vlan, name) in &self.named {
            objects.insert(
                [oid::DOT1Q_VLAN_STATIC_NAME, &[*vlan]].concat(),
                Value::text(name),
            );
        }
        for (vlan, status) in &self.current {
            objects.insert(
                [oid::DOT1Q_VLAN_STATUS, &[0, *vlan]].concat(),
                Value::Integer(*status),
            );
        }
        objects
    }
}

/// The member ports of a bridge's VLANs and the PVIDs of its bridge ports, which the agents of a
/// test simulate by Q-BRIDGE-MIB beside the [`Vlans`] of the bridge.
#[derive(Clone, Debug, Default)]
pub struct Members {
    /// The port lists of `dot1qVlanCurrentTable`: each VLAN, by its VLAN ID, with its egress ports
    /// and its untagged ports, each by its bridge port.
    pub current: Vec<(u32, Vec<u32>, Vec<u32>)>,
    /// The port lists of `dot1qVlanStaticTable`, in the form of `current`.
    pub configured: Vec<(u32, Vec<u32>, Vec<u32>)>,
    /// Each bridge port of `dot1qPortVlanTable`, with its `dot1qPvid`.
    pub pvids: Vec<(u32, u32)>,
}

impl Members {
    /// The objects of the tables: the port lists of `dot1qVlanCurrentTable`, indexed by the time
    /// mark 0 and the VLAN ID; those of `dot1qVlanStaticTable`, indexed by the VLAN ID; and
    /// `dot1qPvid`, indexed by the bridge port.
    #[must_use]
    pub fn objects(&self) -> Objects {
        let mut objects = Objects::new();
        for (vlan, egress, untagged) in &self.current {
            let index = [0, *vlan];
            objects.insert(
                [oid::DOT1Q_VLAN_CURRENT_EGRESS_PORTS, &index].concat(),
                port_list(egress),
            );
            objects.insert(
                [oid::DOT1Q_VLAN_CURRENT_UNTAGGED_PORTS, &index].concat(),
                port_list(untagged),
            );
        }
        for (vlan, egress, untagged) in &self.configured {
            objects.insert(
                [oid::DOT1Q_VLAN_STATIC_EGRESS_PORTS, &[*vlan]].concat(),
                port_list(egress),
            );
            objects.insert(
                [oid::DOT1Q_VLAN_STATIC_UNTAGGED_PORTS, &[*vlan]].concat(),
                port_list(untagged),
            );
        }
        for (port, pvid) in &self.pvids {
            objects.insert([oid::DOT1Q_PVID, &[*port]].concat(), Value::Gauge32(*pvid));
        }
        objects
    }
}

/// A `PortList` of RFC 4363 of the bridge ports: an octet per eight ports, the most significant
/// bit of the first octet bridge port 1. A port 0 names no bit.
fn port_list(ports: &[u32]) -> Value {
    let mut octets = Vec::new();
    for port in ports.iter().filter(|port| **port > 0) {
        let bit = usize::try_from(port - 1).unwrap_or(0);
        if octets.len() <= bit / 8 {
            octets.resize(bit / 8 + 1, 0);
        }
        octets[bit / 8] |= 0x80 >> (bit % 8);
    }
    Value::Octets(octets)
}

/// The spanning tree of a bridge the agents of a test simulate, served by BRIDGE-MIB and RSTP-MIB
/// beside the objects of its [`Device`], and of its [`Bridge`] where it has one.
#[derive(Clone, Debug, Default)]
pub struct SpanningTree {
    /// `dot1dStpPriority`.
    pub priority: u32,
    /// The octets of `dot1dStpDesignatedRoot`, a `BridgeId` of eight: the root's priority, then
    /// its MAC address.
    pub root: Vec<u8>,
    /// `dot1dStpRootCost`.
    pub root_cost: u32,
    /// `dot1dStpRootPort`, a bridge port, 0 for none.
    pub root_port: u32,
    /// `dot1dStpVersion`, such as rstp(2); none where the agent gives none.
    pub version: Option<i64>,
    /// Each bridge port of `dot1dStpPortTable`, with its `dot1dStpPortState`, such as
    /// forwarding(5).
    pub states: Vec<(u32, i64)>,
}

impl SpanningTree {
    /// The objects of the group: its scalars, each with the instance 0, and `dot1dStpPortState`,
    /// indexed by the bridge port.
    #[must_use]
    pub fn objects(&self) -> Objects {
        let mut objects = Objects::new();
        objects.insert(
            oid::DOT1D_STP_PRIORITY.to_vec(),
            Value::Integer(i64::from(self.priority)),
        );
        objects.insert(
            oid::DOT1D_STP_DESIGNATED_ROOT.to_vec(),
            Value::Octets(self.root.clone()),
        );
        objects.insert(
            oid::DOT1D_STP_ROOT_COST.to_vec(),
            Value::Integer(i64::from(self.root_cost)),
        );
        objects.insert(
            oid::DOT1D_STP_ROOT_PORT.to_vec(),
            Value::Integer(i64::from(self.root_port)),
        );
        if let Some(version) = self.version {
            objects.insert(oid::DOT1D_STP_VERSION.to_vec(), Value::Integer(version));
        }
        for (port, state) in &self.states {
            objects.insert(
                [oid::DOT1D_STP_PORT_STATE, &[*port]].concat(),
                Value::Integer(*state),
            );
        }
        objects
    }
}

/// The aggregates of a device the agents of a test simulate, served by IEEE8023-LAG-MIB and by the
/// stack table of IF-MIB beside the objects of its [`Device`].
#[derive(Clone, Debug, Default)]
pub struct Aggregates {
    /// Each row of `dot3adAggPortTable`: the port's interface index, the interface index of the
    /// aggregate it is attached to, 0 for none, and the partner's system.
    pub ports: Vec<(u32, u32, [u8; 6])>,
    /// Each interface of type `ieee8023adLag(161)`, by its index.
    pub interfaces: Vec<u32>,
    /// Each row of `ifStackTable`: the higher and the lower interface, each 0 for none.
    pub stack: Vec<(u32, u32)>,
}

impl Aggregates {
    /// The objects of the tables: `dot3adAggPortTable`, indexed by the port's interface index;
    /// `ifType` of each aggregate's interface, which replaces the type its [`Device`] gives; and
    /// `ifStackStatus`, indexed by the higher and the lower interface, each row active(1).
    #[must_use]
    pub fn objects(&self) -> Objects {
        let mut objects = Objects::new();
        for (port, aggregate, partner) in &self.ports {
            objects.insert(
                [oid::DOT3AD_AGG_PORT_ATTACHED_AGG_ID, &[*port]].concat(),
                Value::Integer(i64::from(*aggregate)),
            );
            objects.insert(
                [oid::DOT3AD_AGG_PORT_PARTNER_OPER_SYSTEM_ID, &[*port]].concat(),
                Value::Octets(partner.to_vec()),
            );
        }
        for index in &self.interfaces {
            objects.insert(
                [oid::IF_TYPE, &[*index]].concat(),
                Value::Integer(oid::IF_TYPE_IEEE8023AD_LAG),
            );
        }
        for (higher, lower) in &self.stack {
            objects.insert(
                [oid::IF_STACK_STATUS, &[*higher, *lower]].concat(),
                Value::Integer(oid::ROW_ACTIVE),
            );
        }
        objects
    }
}

/// The resolution table of a device the agents of a test simulate, served by IP-MIB beside the
/// objects of its [`Device`]. Each entry is dynamic.
#[derive(Clone, Debug, Default)]
pub struct Resolver {
    /// Each entry of `ipNetToPhysicalTable`: the interface index, the IP address, and the MAC
    /// address it resolves to.
    pub physical: Vec<(u32, IpAddr, [u8; 6])>,
    /// Each entry of the deprecated `ipNetToMediaTable`: the interface index, the IPv4 address, and
    /// the MAC address it resolves to.
    pub media: Vec<(u32, Ipv4Addr, [u8; 6])>,
}

impl Resolver {
    /// The objects of the tables: `ipNetToPhysicalTable`, indexed by the interface, the address
    /// type, and the address by its length and octets; and `ipNetToMediaTable`, indexed by the
    /// interface and the four octets of the address.
    #[must_use]
    pub fn objects(&self) -> Objects {
        let mut objects = Objects::new();
        for (interface, address, mac) in &self.physical {
            let (kind, octets) = match address {
                IpAddr::V4(ip) => (oid::INET_IPV4, ip.octets().to_vec()),
                IpAddr::V6(ip) => (oid::INET_IPV6, ip.octets().to_vec()),
            };
            let length = u32::try_from(octets.len()).unwrap_or(0);
            let mut index = vec![*interface, kind, length];
            index.extend(octets.iter().map(|b| u32::from(*b)));
            objects.insert(
                [oid::IP_NET_TO_PHYSICAL_PHYS_ADDRESS, &index].concat(),
                Value::Octets(mac.to_vec()),
            );
            objects.insert(
                [oid::IP_NET_TO_PHYSICAL_TYPE, &index].concat(),
                Value::Integer(oid::NET_TO_DYNAMIC),
            );
        }
        for (interface, address, mac) in &self.media {
            let index = [&[*interface], address.octets().map(u32::from).as_slice()].concat();
            objects.insert(
                [oid::IP_NET_TO_MEDIA_PHYS_ADDRESS, &index].concat(),
                Value::Octets(mac.to_vec()),
            );
            objects.insert(
                [oid::IP_NET_TO_MEDIA_TYPE, &index].concat(),
                Value::Integer(oid::NET_TO_DYNAMIC),
            );
        }
        objects
    }
}
