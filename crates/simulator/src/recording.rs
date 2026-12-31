//! The recording of a real device: the observations a database of `scout serve` stores of it,
//! anonymized, as the test data of record of the domain modules, which are tested through their
//! deriver from generated and recorded observations.
//!
//! A recording is a text file. Its header names its origin. Each observation follows as one line
//! of the bytes of its envelope, `scout.envelope.v1.Observation` with its payload, in hex, in the
//! order stored, below a comment that shows it decoded. Lines that start with `#` are comments.
//!
//! [`anonymize`] replaces every value that could name the device, its network, or its place, by a
//! made-up one (as the specification's *Provenance* constraint asks of the data of our own
//! devices), the same value by the same made-up one throughout, in the order the values first
//! appear, but that the descriptions of the uplinks are numbered first, over the neighbours seen:
//!
//! - a MAC by `02:00:00:00:00:01` on, locally administered; but a router group's virtual MAC (by
//!   `kinds::identifier::is_virtual_router_mac`) by `00:00:5e:00:01:01` on, a VRRP one of RFC 5798
//!   §7.3, and another MAC that names no device (by `kinds::identifier::mac_names_no_device`: a
//!   group or the all-zero) by `03:00:00:00:00:01` on, whose group bit is set; so each names no
//!   device either, and the virtual one stays virtual; and an engine ID of the MAC format by the
//!   same enterprise and that MAC; so the MAC of a forwarding or a resolution entry is made up as
//!   that of the interface or the endpoint it names, a spanning tree's designated root and an
//!   aggregate's partner system as that of the device it names, and an empty one stays;
//! - an IP address within the class its readers ask (`kinds::identifier::names_no_device` and
//!   `left_out_of_own`), a resolution entry's too: a link-local one by `169.254.0.1` on, in the
//!   first `/24` that RFC 3927 keeps from hosts, or by `fe80::1` on; an IPv4 loopback one by
//!   `127.0.0.1` on; any other IPv4 one by `192.0.2.1` on and IPv6 one by `2001:db8::1` on, the
//!   documentation ranges of RFC 5737 and RFC 3849; the unspecified addresses, `::1`, and an empty
//!   one stay; and as its readers read an address in its canonical form, an IPv4-mapped one
//!   (RFC 4291 §2.5.5.2) by the IPv4-mapped form of the address made up for the IPv4 one it
//!   embeds, so `::ffff:169.254.0.7` by `::ffff:169.254.0.1` where it comes first, while
//!   `::ffff:0.0.0.0` stays;
//! - the name of the scope by `lab`, the system name by `switch-1` on, a neighbour's name by
//!   `neighbour-1` on, a serial number by `SERIAL-1` on, and a VLAN's name by `vlan-1` on;
//! - the name of an interface that has a MAC by `eth` and the number it ends in, so that the index
//!   and the number of a port stay as the device numbers them;
//! - an interface's description by `Uplink` where a neighbour is seen at it, by `Port 1` on
//!   elsewhere.
//!
//! The rest stays as the device answered it: the numbers, the states, the system's description
//! and object identifier, a component's names, the names of interfaces without a MAC, a neighbour's
//! port where it is a number and its description, an entry's bridge port, interface index, VLAN,
//! status, and type, a VLAN's number and status, a bridge port's number, interface index, member
//! lists, native VLAN, and state, an aggregate port's interface and aggregate, and a spanning
//! tree's version, priorities, cost, port, and interface index. It fails on what it cannot make up:
//!
//! - a kind it does not know, read by its name and its version, so a later version of a kind
//!   it knows too;
//! - an identifier it does not know, and an engine ID of another format;
//! - a port whose ID is neither a MAC, an address, nor a number;
//! - an interface without a MAC not named by letters followed by digits;
//! - a failure with a reason, or of a step it does not know;
//! - a segment of an observation's ID that reads as a MAC;
//! - more values than the made-up ranges hold: 254 IPv4 addresses of each class, 65,535 IPv6
//!   addresses of each class, 255 virtual MACs, or 65,535 MACs of each of the two other forms.
//!
//! [`suspicious`] checks every text it keeps against a stated shape, and reports that and what of
//! a recording still looks like real data, so that `record` writes no text unread.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::schema::inventory::aggregate_port::v1::AggregatePort;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::schema::net::address::v1::Address;
use core_model::schema::net::resolution::v1::Resolution;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::schema::topology::neighbor::v1::{Neighbor, Port};
use core_model::{Identifier, Kind, Observation, Source};
use prost::Message;

/// The scope every observation of a recording is in.
pub const SCOPE: &str = "lab";

/// Why observations cannot be recorded, or a recording not read.
#[derive(Debug, PartialEq, Eq)]
pub struct RecordingError(pub String);

impl std::fmt::Display for RecordingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RecordingError {}

fn error(message: impl Into<String>) -> RecordingError {
    RecordingError(message.into())
}

/// The made-up values, each by the real value it stands for, in the order first seen.
#[derive(Default)]
struct Made {
    macs: BTreeMap<[u8; 6], [u8; 6]>,
    /// The MACs that name no device but the virtual ones, made up apart from the others.
    groups: BTreeMap<[u8; 6], [u8; 6]>,
    /// The virtual MACs of router groups, made up apart from the others.
    virtuals: BTreeMap<[u8; 6], [u8; 6]>,
    /// The IPv4 addresses by the network of their class, made up apart from each other.
    v4: BTreeMap<[u8; 3], BTreeMap<Ipv4Addr, Ipv4Addr>>,
    /// The IPv6 addresses by the first segment of their class, made up apart from each other.
    v6: BTreeMap<u16, BTreeMap<Ipv6Addr, Ipv6Addr>>,
    systems: BTreeMap<String, String>,
    neighbours: BTreeMap<String, String>,
    serials: BTreeMap<String, String>,
    vlans: BTreeMap<String, String>,
    descriptions: BTreeMap<String, String>,
    ports: usize,
}

/// The made-up value of `real` in `map`, the next one `make` gives for the count of those before.
fn made_up<K: Ord + Clone, V: Clone>(
    map: &mut BTreeMap<K, V>,
    real: &K,
    make: impl FnOnce(usize) -> Result<V, RecordingError>,
) -> Result<V, RecordingError> {
    if let Some(value) = map.get(real) {
        return Ok(value.clone());
    }
    let value = make(map.len() + 1)?;
    map.insert(real.clone(), value.clone());
    Ok(value)
}

/// The six bytes of a MAC written as six pairs of hex digits, apart by `:`, `-`, or a space, or
/// together.
fn mac_bytes(text: &str) -> Option<[u8; 6]> {
    let digits: String = text
        .chars()
        .filter(|c| !matches!(c, ':' | '-' | ' '))
        .collect();
    // Each separator is one byte, so the difference counts them: none, or one between each pair.
    let separators = text.len() - digits.len();
    if digits.len() != 12 || !matches!(separators, 0 | 5) {
        return None;
    }
    let bytes = hex_bytes(&digits)?;
    bytes.try_into().ok()
}

fn mac_text(bytes: [u8; 6]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(":")
}

fn hex_bytes(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

fn hex_text(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, b| {
        let _ = write!(text, "{b:02x}");
        text
    })
}

/// Whether an interface name names a port by its number at the end.
fn is_port_name(name: &str) -> bool {
    name.strip_prefix("eth")
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// A kind it makes up. An observation is of one by its kind's name and version, read through
/// `Observation::is` (API-subject-data-ends-after-absence §30); one of a version it does not know,
/// whose
/// payload may be another message (ARC-protobuf-schemas), is of none.
#[derive(Clone, Copy)]
enum Known {
    Reachable,
    System,
    Component,
    Interface,
    Address,
    Neighbor,
    Forwarding,
    Resolution,
    Vlan,
    BridgePort,
    AggregatePort,
    SpanningTree,
    Failure,
}

impl Known {
    /// The kind it makes up that the observation is of, if any.
    fn of(observation: &Observation) -> Option<Self> {
        use core_model::kinds;
        [
            (Self::Reachable, kinds::REACHABLE),
            (Self::System, kinds::SYSTEM),
            (Self::Component, kinds::COMPONENT),
            (Self::Interface, kinds::INTERFACE),
            (Self::Address, kinds::NET_ADDRESS),
            (Self::Neighbor, kinds::NEIGHBOR),
            (Self::Forwarding, kinds::FORWARDING),
            (Self::Resolution, kinds::RESOLUTION),
            (Self::Vlan, kinds::VLAN),
            (Self::BridgePort, kinds::BRIDGE_PORT),
            (Self::AggregatePort, kinds::AGGREGATE_PORT),
            (Self::SpanningTree, kinds::SPANNING_TREE),
            (Self::Failure, kinds::FAILURE),
        ]
        .into_iter()
        .find_map(|(known, kind)| observation.is(kind).then_some(known))
    }
}

/// The steps a failure may name: those of `adapter-snmp` and of the collector, or none, for the
/// empty list of a target that answered.
const STEPS: &[&str] = &[
    "",
    core_model::kinds::step::CLIENT,
    "target",
    "system",
    "components",
    "interfaces",
    "addresses",
    "lldp",
    "cdp",
    "forwarding",
    "resolution",
    "vlans",
    "bridge-ports",
    "aggregates",
    "spanning-tree",
];

/// The protocols a neighbour may be seen by.
const PROTOCOLS: &[&str] = &["lldp", "cdp"];

fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_digit())
}

/// Whether a text is a word of lowercase letters, such as a collector's name or a state.
fn is_word(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_lowercase())
}

/// Whether a name is letters followed by digits, such as `VLAN1`, or empty.
fn is_letters_then_digits(name: &str) -> bool {
    let digits = name.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    name.is_empty() || digits.len() < name.len() && is_digits(digits)
}

/// Whether a port's label is letters followed by numbers, each after one of `:`, `/`, `.`, or
/// `-` but the first, such as `LAN:3` or `ge7`, or empty.
fn is_port_label(label: &str) -> bool {
    let numbers = label.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    let numbers = numbers
        .strip_prefix([':', '/', '.', '-'])
        .unwrap_or(numbers);
    label.is_empty()
        || numbers.len() < label.len() && numbers.split([':', '/', '.', '-']).all(is_digits)
}

/// Whether a text is one token of a model's or a firmware's name: letters, digits, and `-`, `.`,
/// `_`, `/`, `(`, `)`, with no space, or empty.
fn is_model_name(text: &str) -> bool {
    text.chars()
        .all(|c| c.is_ascii_alphanumeric() || "-._/()".contains(c))
}

/// Whether a text is a run's ID: `run-` and one or two numbers apart by `-`.
fn is_run(text: &str) -> bool {
    text.strip_prefix("run-")
        .is_some_and(|n| n.split('-').count() <= 2 && n.split('-').all(is_digits))
}

/// Whether a segment of an observation's ID that is no address is a collector's name, a run's ID,
/// or one or two numbers apart by `-`.
fn is_id_segment(segment: &str) -> bool {
    is_word(segment)
        || is_run(segment)
        || segment.split('-').count() <= 2 && segment.split('-').all(is_digits)
}

impl Made {
    /// The made-up MAC of a real one, of the same class: `00:00:5e:00:01` and a number where the
    /// real one is a virtual MAC of a router group, `03:00:00` and a number where it names no
    /// device otherwise, `02:00:00` and a number elsewhere.
    fn mac(&mut self, real: [u8; 6]) -> Result<[u8; 6], RecordingError> {
        use core_model::kinds::identifier;
        let text = mac_text(real);
        if identifier::is_virtual_router_mac(&text) {
            return made_up(&mut self.virtuals, &real, |n| {
                u8::try_from(n)
                    .map(|n| [0, 0, 0x5e, 0, 1, n])
                    .map_err(|_| error("more virtual MACs than the 255 that VRRP for IPv4 has"))
            });
        }
        let (map, first) = if identifier::mac_names_no_device(&text) {
            (&mut self.groups, 0x03)
        } else {
            (&mut self.macs, 0x02)
        };
        made_up(map, &real, |n| {
            let [high, low] = u16::try_from(n)
                .map_err(|_| error("more MACs than a recording has room for"))?
                .to_be_bytes();
            Ok([first, 0, 0, 0, high, low])
        })
    }

    fn mac_of(&mut self, text: &str) -> Result<String, RecordingError> {
        let real = mac_bytes(text).ok_or_else(|| error(format!("not a MAC: {text:?}")))?;
        Ok(mac_text(self.mac(real)?))
    }

    /// The made-up MAC of a text, or none where the device gave none.
    fn mac_unless_empty(&mut self, text: &str) -> Result<String, RecordingError> {
        if text.is_empty() {
            Ok(String::new())
        } else {
            self.mac_of(text)
        }
    }

    /// The made-up address of a real one, of the class its readers read in its canonical form: a
    /// link-local one in `169.254.0.0/24` or `fe80::/112`, a loopback one in `127.0.0.0/24`, and
    /// any other in `192.0.2.0/24` or `2001:db8::/32`, numbered from 1 within its class; an
    /// IPv4-mapped one as the IPv4-mapped form of the address made up for the IPv4 address it
    /// embeds; the unspecified addresses, their IPv4-mapped form, and `::1` stay.
    fn address(&mut self, real: IpAddr) -> Result<IpAddr, RecordingError> {
        if real.to_canonical().is_unspecified() || real.is_loopback() && real.is_ipv6() {
            return Ok(real);
        }
        match real {
            IpAddr::V4(v4) => self.v4_address(v4).map(IpAddr::V4),
            IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
                Some(v4) => self
                    .v4_address(v4)
                    .map(|made| IpAddr::V6(made.to_ipv6_mapped())),
                None => {
                    let (first, second) = if v6.is_unicast_link_local() {
                        (0xfe80, 0)
                    } else {
                        (0x2001, 0xdb8)
                    };
                    made_up(self.v6.entry(first).or_default(), &v6, |n| {
                        let n = u16::try_from(n)
                            .map_err(|_| error("more IPv6 addresses than made up"))?;
                        Ok(Ipv6Addr::new(first, second, 0, 0, 0, 0, 0, n))
                    })
                    .map(IpAddr::V6)
                }
            },
        }
    }

    /// The made-up IPv4 address of a real one that is not unspecified, of the same class.
    fn v4_address(&mut self, v4: Ipv4Addr) -> Result<Ipv4Addr, RecordingError> {
        let net = if v4.is_link_local() {
            [169, 254, 0]
        } else if v4.is_loopback() {
            [127, 0, 0]
        } else {
            [192, 0, 2]
        };
        let [a, b, c] = net;
        made_up(self.v4.entry(net).or_default(), &v4, |n| {
            u8::try_from(n)
                .ok()
                .filter(|&n| n < 255)
                .map(|n| Ipv4Addr::new(a, b, c, n))
                .ok_or_else(|| error(format!("more IPv4 addresses than {a}.{b}.{c}.0/24 holds")))
        })
    }

    fn address_of(&mut self, text: &str) -> Result<String, RecordingError> {
        let real: IpAddr = text
            .parse()
            .map_err(|_| error(format!("not an IP address: {text:?}")))?;
        Ok(self.address(real)?.to_string())
    }

    /// An engine ID of RFC 3411's MAC format: the enterprise with its high bit set, the format 3,
    /// and the MAC, written in hex.
    fn engine_id(&mut self, text: &str) -> Result<String, RecordingError> {
        let bytes = hex_bytes(text).unwrap_or_default();
        match bytes.as_slice() {
            [e0, e1, e2, e3, 3, mac @ ..] if e0 & 0x80 != 0 && mac.len() == 6 => {
                let mac = self.mac(mac.try_into().unwrap_or_default())?;
                Ok(hex_text(&[&[*e0, *e1, *e2, *e3, 3], &mac[..]].concat()))
            }
            _ => Err(error(format!(
                "an engine ID of a format not anonymized: {text:?}"
            ))),
        }
    }

    fn named(map: &mut BTreeMap<String, String>, real: &str, prefix: &str) -> String {
        if real.is_empty() {
            return String::new();
        }
        made_up(map, &real.to_owned(), |n| Ok(format!("{prefix}{n}"))).unwrap_or_default()
    }

    fn identifier(&mut self, identifier: &Identifier) -> Result<Identifier, RecordingError> {
        use core_model::kinds::identifier as kind;
        let Identifier {
            kind: identifier_kind,
            value,
        } = identifier;
        let value = match identifier_kind.as_str() {
            kind::ADDRESS => self.address_of(value)?,
            kind::ENGINE_ID => self.engine_id(value)?,
            kind::CHASSIS_ID | kind::MAC => self.mac_of(value)?,
            kind::NAME => Self::named(&mut self.systems, value, "switch-"),
            kind::SERIAL => Self::named(&mut self.serials, value, "SERIAL-"),
            other => return Err(error(format!("an identifier not anonymized: {other}"))),
        };
        Ok(Identifier {
            kind: identifier_kind.clone(),
            value,
        })
    }

    /// A segment of an observation's ID: an address made up, any other kept. No segment of an ID
    /// is a MAC, so one that reads as a MAC, such as twelve hex digits, fails rather than be taken
    /// for one.
    fn segment(&mut self, segment: &str) -> Result<String, RecordingError> {
        if segment.parse::<IpAddr>().is_ok() {
            self.address_of(segment)
        } else if mac_bytes(segment).is_some() {
            Err(error(format!(
                "a segment of an ID that reads as a MAC: {segment:?}"
            )))
        } else {
            Ok(segment.to_owned())
        }
    }

    fn description(&mut self, real: &str) -> String {
        if real.is_empty() {
            return String::new();
        }
        let ports = &mut self.ports;
        made_up(&mut self.descriptions, &real.to_owned(), |_| {
            *ports += 1;
            Ok(format!("Port {ports}"))
        })
        .unwrap_or_default()
    }

    fn port(&mut self, port: &Port, local: bool) -> Result<Port, RecordingError> {
        use core_model::kinds::port_id;
        let Port {
            id,
            id_type,
            description,
            number,
        } = port;
        let id = match id_type.as_str() {
            port_id::MAC => self.mac_of(id)?,
            port_id::NETWORK_ADDRESS => self.address_of(id)?,
            _ if is_digits(id) => id.clone(),
            other => {
                let side = if local { "local" } else { "neighbour's" };
                return Err(error(format!("a {side} port not anonymized: {other}")));
            }
        };
        let description = if local {
            self.description(description)
        } else {
            description.clone()
        };
        Ok(Port {
            id,
            id_type: id_type.clone(),
            description,
            number: *number,
        })
    }

    fn interface(&mut self, interface: Interface) -> Result<Interface, RecordingError> {
        let Interface {
            index,
            mut name,
            r#type,
            mut mac,
            speed_bps,
            admin_state,
            oper_state,
            description,
        } = interface;
        if !mac.is_empty() {
            mac = self.mac_of(&mac)?;
            let number = name.trim_start_matches(|c: char| !c.is_ascii_digit());
            if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
                return Err(error(format!("a port name without its number: {name:?}")));
            }
            name = format!("eth{number}");
        } else if !is_letters_then_digits(&name) {
            return Err(error(format!(
                "an interface without a MAC not named by letters and digits: {name:?}"
            )));
        }
        Ok(Interface {
            index,
            name,
            r#type,
            mac,
            speed_bps,
            admin_state,
            oper_state,
            description: self.description(&description),
        })
    }

    fn neighbor(&mut self, neighbor: Neighbor) -> Result<Neighbor, RecordingError> {
        let Neighbor {
            management_addresses,
            protocol,
            local_port,
            chassis_id,
            port,
            name,
        } = neighbor;
        let chassis_id = self.mac_unless_empty(&chassis_id)?;
        Ok(Neighbor {
            management_addresses: management_addresses
                .iter()
                .map(|a| self.address_of(a))
                .collect::<Result<_, _>>()?,
            protocol,
            local_port: local_port
                .as_ref()
                .map(|p| self.port(p, true))
                .transpose()?,
            chassis_id,
            port: port.as_ref().map(|p| self.port(p, false)).transpose()?,
            name: Self::named(&mut self.neighbours, &name, "neighbour-"),
        })
    }

    fn forwarding(&mut self, entry: Forwarding) -> Result<Forwarding, RecordingError> {
        let Forwarding {
            mac,
            interface_index,
            bridge_port,
            vlan,
            status,
        } = entry;
        Ok(Forwarding {
            mac: self.mac_unless_empty(&mac)?,
            interface_index,
            bridge_port,
            vlan,
            status,
        })
    }

    fn resolution(&mut self, entry: Resolution) -> Result<Resolution, RecordingError> {
        let Resolution {
            address,
            mac,
            interface_index,
            r#type,
        } = entry;
        Ok(Resolution {
            address: if address.is_empty() {
                address
            } else {
                self.address_of(&address)?
            },
            mac: self.mac_unless_empty(&mac)?,
            interface_index,
            r#type,
        })
    }

    fn vlan(&mut self, vlan: Vlan) -> Vlan {
        let Vlan { vlan, name, status } = vlan;
        Vlan {
            vlan,
            name: Self::named(&mut self.vlans, &name, "vlan-"),
            status,
        }
    }

    fn aggregate_port(&mut self, port: AggregatePort) -> Result<AggregatePort, RecordingError> {
        let AggregatePort {
            interface_index,
            aggregate_index,
            partner_system,
        } = port;
        Ok(AggregatePort {
            interface_index,
            aggregate_index,
            partner_system: self.mac_unless_empty(&partner_system)?,
        })
    }

    fn spanning_tree(&mut self, tree: SpanningTree) -> Result<SpanningTree, RecordingError> {
        let SpanningTree {
            version,
            priority,
            root_priority,
            root_mac,
            root_cost,
            root_port,
            root_interface_index,
        } = tree;
        Ok(SpanningTree {
            version,
            priority,
            root_priority,
            root_mac: self.mac_unless_empty(&root_mac)?,
            root_cost,
            root_port,
            root_interface_index,
        })
    }

    fn failure(&mut self, failure: Failure) -> Result<Failure, RecordingError> {
        let Failure {
            target,
            step,
            reason,
            answered,
        } = failure;
        if !STEPS.contains(&step.as_str()) {
            return Err(error(format!("a failure of a step not known: {step:?}")));
        }
        if !reason.is_empty() {
            return Err(error(format!(
                "a failure with its reason, at step {step:?}"
            )));
        }
        Ok(Failure {
            target: self.address_of(&target)?,
            step,
            reason,
            answered,
        })
    }

    fn payload(
        &mut self,
        known: Known,
        kind: &Kind,
        payload: &[u8],
    ) -> Result<Vec<u8>, RecordingError> {
        fn decoded<M: Message + Default>(kind: &Kind, payload: &[u8]) -> Result<M, RecordingError> {
            M::decode(payload).map_err(|e| error(format!("a {kind} that does not decode: {e}")))
        }
        Ok(match known {
            Known::Reachable => {
                let Reachable { address } = decoded(kind, payload)?;
                Reachable {
                    address: self.address_of(&address)?,
                }
                .encode_to_vec()
            }
            Known::System => {
                let System {
                    name,
                    description,
                    object_id,
                    uptime_centiseconds,
                    services,
                    vendor,
                    model,
                } = decoded(kind, payload)?;
                System {
                    name: Self::named(&mut self.systems, &name, "switch-"),
                    description,
                    object_id,
                    uptime_centiseconds,
                    services,
                    vendor,
                    model,
                }
                .encode_to_vec()
            }
            Known::Component => {
                let Component {
                    name,
                    class,
                    model,
                    serial_number,
                    firmware,
                } = decoded(kind, payload)?;
                Component {
                    name,
                    class,
                    model,
                    serial_number: Self::named(&mut self.serials, &serial_number, "SERIAL-"),
                    firmware,
                }
                .encode_to_vec()
            }
            Known::Interface => self.interface(decoded(kind, payload)?)?.encode_to_vec(),
            Known::Address => {
                let Address {
                    address,
                    interface_index,
                    prefix_length,
                } = decoded(kind, payload)?;
                Address {
                    address: self.address_of(&address)?,
                    interface_index,
                    prefix_length,
                }
                .encode_to_vec()
            }
            Known::Neighbor => self.neighbor(decoded(kind, payload)?)?.encode_to_vec(),
            Known::Forwarding => self.forwarding(decoded(kind, payload)?)?.encode_to_vec(),
            Known::Resolution => self.resolution(decoded(kind, payload)?)?.encode_to_vec(),
            Known::Vlan => self.vlan(decoded(kind, payload)?).encode_to_vec(),
            // Every field of a bridge port is a number, a list of numbers, or a state.
            Known::BridgePort => decoded::<BridgePort>(kind, payload)?.encode_to_vec(),
            Known::AggregatePort => self
                .aggregate_port(decoded(kind, payload)?)?
                .encode_to_vec(),
            Known::SpanningTree => self.spanning_tree(decoded(kind, payload)?)?.encode_to_vec(),
            Known::Failure => self.failure(decoded(kind, payload)?)?.encode_to_vec(),
        })
    }

    fn observation(&mut self, observation: &Observation) -> Result<Observation, RecordingError> {
        let Observation {
            id,
            source,
            observed_at_ms,
            scope: _,
            subject,
            kind,
            complete,
            payload,
        } = observation;
        let Some(
            the_kind @ Kind {
                name: kind_name,
                version,
            },
        ) = kind
        else {
            return Err(error(format!("an observation without a kind: {id}")));
        };
        // A kind it does not know is refused, whether its payload is empty or not.
        let Some(known) = Known::of(observation) else {
            return Err(error(format!("a kind not anonymized: {the_kind}")));
        };
        let source = source.as_ref().map(
            |Source {
                 collector,
                 adapter,
                 run,
             }| Source {
                collector: collector.clone(),
                adapter: adapter.clone(),
                run: run.clone(),
            },
        );
        Ok(Observation {
            id: id
                .split('/')
                .map(|s| self.segment(s))
                .collect::<Result<Vec<_>, _>>()?
                .join("/"),
            source,
            observed_at_ms: *observed_at_ms,
            scope: SCOPE.to_owned(),
            subject: subject
                .iter()
                .map(|i| self.identifier(i))
                .collect::<Result<_, _>>()?,
            kind: Some(Kind {
                name: kind_name.clone(),
                version: *version,
            }),
            complete: *complete,
            payload: if payload.is_empty() {
                Vec::new()
            } else {
                self.payload(known, the_kind, payload)?
            },
        })
    }
}

/// The observations with every value that could name the device, its network, or its place made
/// up, as the module says.
///
/// # Errors
///
/// Fails on a kind, an identifier, or a value it does not know how to make up.
pub fn anonymize(observations: &[Observation]) -> Result<Vec<Observation>, RecordingError> {
    let mut values = Made::default();
    // The description of a port a neighbour is seen at is an uplink's, named first.
    for observation in observations {
        let neighbour = observation.is(core_model::kinds::NEIGHBOR);
        if !neighbour {
            continue;
        }
        let Ok(neighbor) = Neighbor::decode(observation.payload.as_slice()) else {
            continue;
        };
        if let Some(local) = neighbor.local_port.filter(|p| !p.description.is_empty()) {
            made_up(&mut values.descriptions, &local.description, |n| {
                Ok(if n == 1 {
                    "Uplink".to_owned()
                } else {
                    format!("Uplink {n}")
                })
            })?;
        }
    }
    let mut anonymous = Vec::with_capacity(observations.len());
    for observation in observations {
        anonymous.push(values.observation(observation)?);
    }
    Ok(anonymous)
}

/// The lines that open every recording, before the line of its origin.
const HEADER: &str = "\
# The recording of a real device: the observations a database of `scout serve` stored of it,
# anonymized and written by `simulator record` (crates/simulator/src/recording.rs), which says what
# it makes up. Do not edit it: the test of that file reads it as what the command writes.
# Each line below a comment is one observation, `scout.envelope.v1.Observation` with its payload,
# in hex, in the order stored; the comment above it shows it decoded.
";

/// The prefix of the line that names a recording's origin.
const ORIGIN: &str = "# Origin: ";

/// The payload of an observation decoded, for a reader of a recording.
fn decoded(observation: &Observation) -> String {
    let payload = observation.payload.as_slice();
    let shown = match Known::of(observation) {
        _ if payload.is_empty() => Ok("(no entry)".to_owned()),
        Some(Known::Reachable) => Reachable::decode(payload).map(|p| format!("{p:?}")),
        Some(Known::System) => System::decode(payload).map(|p| format!("{p:?}")),
        Some(Known::Component) => Component::decode(payload).map(|p| format!("{p:?}")),
        Some(Known::Interface) => Interface::decode(payload).map(|p| format!("{p:?}")),
        Some(Known::Address) => Address::decode(payload).map(|p| format!("{p:?}")),
        Some(Known::Neighbor) => Neighbor::decode(payload).map(|p| format!("{p:?}")),
        Some(Known::Forwarding) => Forwarding::decode(payload).map(|p| format!("{p:?}")),
        Some(Known::Resolution) => Resolution::decode(payload).map(|p| format!("{p:?}")),
        Some(Known::Vlan) => Vlan::decode(payload).map(|p| format!("{p:?}")),
        Some(Known::BridgePort) => BridgePort::decode(payload).map(|p| format!("{p:?}")),
        Some(Known::AggregatePort) => AggregatePort::decode(payload).map(|p| format!("{p:?}")),
        Some(Known::SpanningTree) => SpanningTree::decode(payload).map(|p| format!("{p:?}")),
        Some(Known::Failure) => Failure::decode(payload).map(|p| format!("{p:?}")),
        None => Ok(format!("{payload:?}")),
    };
    shown.unwrap_or_else(|e| format!("(does not decode: {e})"))
}

/// The recording of the observations, from the origin given.
#[must_use]
pub fn render(origin: &str, observations: &[Observation]) -> String {
    let mut text = format!("{HEADER}{ORIGIN}{origin}\n");
    for observation in observations {
        let subject: Vec<String> = observation
            .subject
            .iter()
            .map(|i| format!("{}={}", i.kind, i.value))
            .collect();
        let kind = observation
            .kind
            .as_ref()
            .map_or_else(String::new, ToString::to_string);
        let complete = if observation.complete {
            "complete"
        } else {
            "incomplete"
        };
        let _ = writeln!(
            text,
            "\n# {} {kind} {complete} [{}]\n# {}\n{}",
            observation.id,
            subject.join(" "),
            decoded(observation),
            hex_text(&observation.encode_to_vec())
        );
    }
    text
}

/// The origin and the observations of a recording.
///
/// # Errors
///
/// Fails on a line that is neither a comment nor an observation in hex.
pub fn parse(text: &str) -> Result<(String, Vec<Observation>), RecordingError> {
    let origin = text
        .lines()
        .find_map(|line| line.strip_prefix(ORIGIN))
        .ok_or_else(|| error("a recording without its origin"))?
        .to_owned();
    let observations = text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .map(|(n, line)| {
            hex_bytes(line)
                .and_then(|bytes| Observation::decode(bytes.as_slice()).ok())
                .ok_or_else(|| error(format!("line {} is no observation", n + 1)))
        })
        .collect::<Result<_, _>>()?;
    Ok((origin, observations))
}

/// Whether a made-up name is the prefix and a number from one on, or empty.
fn is_made(name: &str, prefix: &str) -> bool {
    name.is_empty()
        || name
            .strip_prefix(prefix)
            .and_then(|n| n.parse::<u32>().ok())
            .is_some_and(|n| n > 0)
}

/// What of the observations, their payloads decoded, looks like real data rather than the made-up
/// values of [`anonymize`]: each finding names the observation and what it holds. It reads no
/// real value; it checks these shapes:
///
/// - a MAC, six pairs of hex digits or three groups of four, apart by `:`, `-`, `.`, or a space,
///   starts with `02:00:00`, `03:00:00`, or `00:00:5e:00:01`, so that a real VRRP MAC passes as
///   well, as it names no device;
/// - a run of exactly twelve hex digits, or of more with a letter among them, a MAC or an engine
///   ID written together, ends in twelve digits that start with `020000`, `030000`, or
///   `00005e0001`;
/// - the kind is one it makes up, by its name and its version, and its payload decodes;
/// - an IPv4 address is `0.0.0.0` or in `192.0.2.0/24`, `169.254.0.0/24`, or `127.0.0.0/24`, and
///   an IPv6 address `::`, `::1`, or in `2001:db8::/32` or `fe80::/112`; an IPv4-mapped address
///   is read in its canonical form, as the IPv4 address it embeds;
/// - the scope is `lab`, a system name `switch-<n>`, a neighbour's name `neighbour-<n>`, a serial
///   number `SERIAL-<n>`, a VLAN's name `vlan-<n>`, an interface with a MAC is named `eth<n>`, and
///   an interface's or a local port's description is `Uplink`, `Uplink <n>`, or `Port <n>`, each
///   where set;
/// - the text it keeps is of these shapes, each where set:
///   - a segment of an observation's ID that is no address is a word of lowercase letters (the
///     collector), `run-` and one or two numbers apart by `-`, or one or two such numbers;
///   - the source's collector and adapter are words of lowercase letters, and its run is as above;
///   - an identifier is of a kind the core names;
///   - the system's description, vendor, and model, and a component's name, class, model, and
///     firmware, are one token of letters, digits, and `-`, `.`, `_`, `/`, `(`, `)`, with no space;
///   - the system's object identifier is numbers apart by `.`;
///   - an interface without a MAC is named by letters followed by digits, such as `VLAN1`, and an
///     interface's states are words of lowercase letters;
///   - a neighbour is seen by `lldp` or `cdp`, a port's kind of ID is one `kinds::port_id` names,
///     and a port's ID is a number, an address, or a MAC;
///   - a neighbour's port description is letters followed by numbers, each after one of `:`, `/`,
///     `.`, or `-` but the first, such as `LAN:3`;
///   - a forwarding entry's status and a resolution entry's type are words of lowercase letters;
///   - a VLAN's status, a bridge port's state, and a spanning tree's version are words of
///     lowercase letters;
///   - a failure names a step of `adapter-snmp` or of the collector, or none, and no reason.
///
/// What it keeps unread are the numbers: the indexes, types, speeds, uptime, services, prefix
/// lengths, port numbers, bridge ports, VLANs, member lists, aggregates, priorities, costs, and
/// the time an observation was made. A designated root and a partner system are MACs, read as
/// such.
#[must_use]
pub fn suspicious(observations: &[Observation]) -> Vec<String> {
    let mut found = Vec::new();
    for observation in observations {
        let mut shown = observation.clone();
        shown.payload = Vec::new();
        let text = format!("{shown:?} {}", decoded(observation));
        let tokens = text.split(|c: char| !(c.is_ascii_hexdigit() || ":.- ".contains(c)));
        for token in tokens {
            if let Some(why) = real_looking(token) {
                found.push(format!("{}: {why}", observation.id));
            }
        }
        for why in unmade(observation) {
            found.push(format!("{}: {why}", observation.id));
        }
    }
    found
}

/// Whether hex digits are those of a made-up MAC, written together.
fn is_made_mac(digits: &str) -> bool {
    let digits = digits.to_ascii_lowercase();
    digits.starts_with("020000") || digits.starts_with("030000") || digits.starts_with("00005e0001")
}

/// Why a token of hex digits, `:`, `.`, `-`, and spaces looks like a real address, if it does.
fn real_looking(raw: &str) -> Option<String> {
    let token = raw.trim_matches(|c: char| ":.- ".contains(c));
    let pieces: Vec<&str> = token.split([':', '.', '-', ' ']).collect();
    for piece in &pieces {
        // At least twelve digits, and exactly twelve unless a letter is among them. Written so, as
        // `== 12 || > 12 && letter` let `>` be `>=` alike: that mutant could not be decided.
        let together = piece.len() >= 12
            && (piece.len() == 12 || piece.chars().any(|c| c.is_ascii_alphabetic()));
        if together && !is_made_mac(&piece[piece.len() - 12..]) {
            return Some(format!("hex digits {piece} not of a made-up MAC"));
        }
    }
    // A leading `::` is part of an IPv6 address, such as `::1` or `::ffff:192.0.2.1`. A trailing
    // `::` is too, such as `fe80:1::`, but the trimmed word may be an address or the piece of a
    // MAC, such as `198.51.100.1::`: each word is read trimmed, and one that ends in `::` is read
    // with it as well. The `.` and `-` after a trailing `::`, as at the end of a sentence, such as
    // `fe80:1::.`, are trimmed off the word read with it.
    let words = raw.split(' ').map(|word| {
        let punctuation = |c: char| ":.-".contains(c);
        let word = if word.starts_with("::") {
            word
        } else {
            word.trim_start_matches(punctuation)
        };
        let kept = word.trim_end_matches(['.', '-']);
        (
            word.trim_end_matches(punctuation),
            kept.ends_with("::").then_some(kept),
        )
    });
    // An IPv4-mapped address written in hex, such as `::ffff:c633:6407`, is no MAC: the MAC
    // shapes are read in the other words of the token.
    let mapped = |word: &&str| {
        word.parse::<Ipv6Addr>()
            .is_ok_and(|v6| v6.to_ipv4_mapped().is_some())
    };
    let pieces: Vec<&str> = words
        .clone()
        .map(|(trimmed, _)| trimmed)
        .filter(|word| !mapped(word))
        .flat_map(|word| word.split([':', '.', '-']))
        .collect();
    let mac_in = |count: usize, length: usize| {
        pieces.windows(count).any(|window| {
            window.iter().all(|p| p.len() == length) && !is_made_mac(&window.concat())
        })
    };
    if mac_in(6, 2) || mac_in(3, 4) {
        return Some(format!("the MAC {token}"));
    }
    let made_v4 = |v4: Ipv4Addr| {
        let [a, b, c, _] = v4.octets();
        v4.is_unspecified() || [[192, 0, 2], [169, 254, 0], [127, 0, 0]].contains(&[a, b, c])
    };
    // Every word is read: an address not made up may follow a made-up one in the same token.
    for word in words.flat_map(|(trimmed, kept)| [Some(trimmed), kept].into_iter().flatten()) {
        if let Ok(v4) = word.parse::<Ipv4Addr>()
            && !made_v4(v4)
        {
            return Some(format!("the IPv4 address {word}"));
        }
        if word.matches(':').count() >= 2
            && let Ok(v6) = word.parse::<Ipv6Addr>()
        {
            // An IPv4-mapped address is read in its canonical form, as its IPv4 address.
            let made = match v6.to_ipv4_mapped() {
                Some(v4) => made_v4(v4),
                None => {
                    v6.is_unspecified()
                        || v6.is_loopback()
                        || v6.segments()[..2] == [0x2001, 0xdb8]
                        || v6.segments()[..7] == [0xfe80, 0, 0, 0, 0, 0, 0]
                }
            };
            if !made {
                return Some(format!("the IPv6 address {word}"));
            }
        }
    }
    None
}

/// Why the text of a port is not made up or of its shape, if it is not: its ID is a number, an
/// address, or a MAC, its kind of ID is one `core_model::kinds::port_id` names, and its
/// description is made up at a local port and a label at a neighbour's.
fn unmade_port(port: &Port, local: bool, check: &mut impl FnMut(bool, &str, &str)) {
    use core_model::kinds::port_id;
    let Port {
        id,
        id_type,
        description,
        number: _,
    } = port;
    let id_types = [
        port_id::INTERFACE_INDEX,
        port_id::INTERFACE_NAME,
        port_id::MAC,
        port_id::LOCAL,
        port_id::INTERFACE_ALIAS,
        port_id::PORT_COMPONENT,
        port_id::NETWORK_ADDRESS,
        port_id::AGENT_CIRCUIT_ID,
    ];
    check(
        id_types.contains(&id_type.as_str()),
        "port's kind of ID",
        id_type,
    );
    let shaped = is_digits(id) || id.parse::<IpAddr>().is_ok() || mac_bytes(id).is_some();
    check(shaped, "port's ID", id);
    if local {
        check(
            is_made_description(description),
            "local port's description",
            description,
        );
    } else {
        check(
            is_port_label(description),
            "neighbour's port description",
            description,
        );
    }
}

/// Whether a description is one [`anonymize`] makes up, or empty.
fn is_made_description(text: &str) -> bool {
    text == "Uplink" || is_made(text, "Uplink ") || is_made(text, "Port ")
}

/// Why the text of an observation is not made up or of its shape, if it is not. Each field of each
/// message is named here, as made up, as of a shape, as a number, or as an address or a MAC that
/// [`real_looking`] reads.
fn unmade(observation: &Observation) -> Vec<String> {
    let mut found = Vec::new();
    let mut check = |ok: bool, what: &str, value: &str| {
        if !ok {
            found.push(format!("the {what} {value:?}"));
        }
    };
    let kind = unmade_envelope(observation, &mut check);
    unmade_payload(
        Known::of(observation),
        &kind,
        &observation.payload,
        &mut check,
    );
    found
}

/// What [`unmade`] finds in the envelope of an observation, and its kind, named with its version.
fn unmade_envelope(observation: &Observation, check: &mut impl FnMut(bool, &str, &str)) -> String {
    use core_model::kinds;
    let Observation {
        id,
        source,
        observed_at_ms: _,
        scope,
        subject,
        kind,
        complete: _,
        payload: _,
    } = observation;
    for segment in id.split('/') {
        let shaped = segment.parse::<IpAddr>().is_ok() || is_id_segment(segment);
        check(shaped, "segment of the ID", segment);
    }
    if let Some(Source {
        collector,
        adapter,
        run,
    }) = source
    {
        check(is_word(collector), "collector", collector);
        check(is_word(adapter), "adapter", adapter);
        check(is_run(run), "run", run);
    }
    check(scope == SCOPE, "scope", scope);
    for Identifier { kind, value } in subject {
        match kind.as_str() {
            kinds::identifier::NAME => check(is_made(value, "switch-"), "name", value),
            kinds::identifier::SERIAL => check(is_made(value, "SERIAL-"), "serial", value),
            kinds::identifier::ADDRESS
            | kinds::identifier::ENGINE_ID
            | kinds::identifier::CHASSIS_ID
            | kinds::identifier::MAC => {}
            other => check(false, "kind of identifier", other),
        }
    }
    kind.as_ref().map_or_else(String::new, ToString::to_string)
}

/// The payload decoded, or the default after a finding that it does not decode.
fn decoded_or<T: prost::Message + Default>(
    kind: &str,
    payload: &[u8],
    check: &mut impl FnMut(bool, &str, &str),
) -> T {
    T::decode(payload).unwrap_or_else(|_| {
        check(false, "payload", kind);
        T::default()
    })
}

/// What [`unmade`] finds in a forwarding or a resolution entry: its status or its type is a word.
fn unmade_entry(
    known: Option<Known>,
    kind: &str,
    payload: &[u8],
    check: &mut impl FnMut(bool, &str, &str),
) {
    // The MAC and the address are read by `real_looking`, the rest are numbers.
    let (what, word) = match known {
        Some(Known::Forwarding) => {
            let Forwarding {
                mac: _,
                interface_index: _,
                bridge_port: _,
                vlan: _,
                status,
            } = decoded_or::<Forwarding>(kind, payload, check);
            ("forwarding status", status)
        }
        Some(Known::Resolution) => {
            let Resolution {
                address: _,
                mac: _,
                interface_index: _,
                r#type,
            } = decoded_or::<Resolution>(kind, payload, check);
            ("resolution type", r#type)
        }
        _ => return,
    };
    check(word.is_empty() || is_word(&word), what, &word);
}

/// What [`unmade`] finds in an interface: its name is of its shape, its states are words, and its
/// description is made up.
fn unmade_interface(kind: &str, payload: &[u8], check: &mut impl FnMut(bool, &str, &str)) {
    let Interface {
        index: _,
        name,
        r#type: _,
        mac,
        speed_bps: _,
        admin_state,
        oper_state,
        description,
    } = decoded_or::<Interface>(kind, payload, check);
    if mac.is_empty() {
        check(is_letters_then_digits(&name), "interface name", &name);
    } else {
        check(is_port_name(&name), "port name", &name);
    }
    for state in [&admin_state, &oper_state] {
        check(state.is_empty() || is_word(state), "state", state);
    }
    check(
        is_made_description(&description),
        "description",
        &description,
    );
}

/// What [`unmade`] finds in a bridge's entry: a VLAN's name is made up, and its status, a bridge
/// port's state, and a spanning tree's version are words.
fn unmade_bridge(
    known: Option<Known>,
    kind: &str,
    payload: &[u8],
    check: &mut impl FnMut(bool, &str, &str),
) {
    // The designated root and the partner system are read by `real_looking`, the rest are numbers.
    let (what, word) = match known {
        Some(Known::Vlan) => {
            let Vlan {
                vlan: _,
                name,
                status,
            } = decoded_or::<Vlan>(kind, payload, check);
            check(is_made(&name, "vlan-"), "VLAN name", &name);
            ("VLAN status", status)
        }
        Some(Known::BridgePort) => {
            let BridgePort {
                bridge_port: _,
                interface_index: _,
                tagged: _,
                untagged: _,
                native_vlan: _,
                state,
            } = decoded_or::<BridgePort>(kind, payload, check);
            ("bridge port state", state)
        }
        Some(Known::SpanningTree) => {
            let SpanningTree {
                version,
                priority: _,
                root_priority: _,
                root_mac: _,
                root_cost: _,
                root_port: _,
                root_interface_index: _,
            } = decoded_or::<SpanningTree>(kind, payload, check);
            ("spanning tree version", version)
        }
        _ => {
            let AggregatePort {
                interface_index: _,
                aggregate_index: _,
                partner_system: _,
            } = decoded_or::<AggregatePort>(kind, payload, check);
            return;
        }
    };
    check(word.is_empty() || is_word(&word), what, &word);
}

/// What [`unmade`] finds in the payload of an observation of the kind it makes up given, or that
/// it is of none, by the kind named.
fn unmade_payload(
    known: Option<Known>,
    kind: &str,
    payload: &[u8],
    check: &mut impl FnMut(bool, &str, &str),
) {
    match known {
        Some(Known::System) => {
            let System {
                name,
                description,
                object_id,
                uptime_centiseconds: _,
                services: _,
                vendor,
                model,
            } = decoded_or::<System>(kind, payload, check);
            check(is_made(&name, "switch-"), "system name", &name);
            check(
                is_model_name(&description),
                "system description",
                &description,
            );
            let oid = object_id.is_empty() || object_id.split('.').all(is_digits);
            check(oid, "object identifier", &object_id);
            check(is_model_name(&vendor), "vendor", &vendor);
            check(is_model_name(&model), "model", &model);
        }
        Some(Known::Component) => {
            let Component {
                name,
                class,
                model,
                serial_number,
                firmware,
            } = decoded_or::<Component>(kind, payload, check);
            check(is_model_name(&name), "component's name", &name);
            check(is_model_name(&class), "component's class", &class);
            check(is_model_name(&model), "component's model", &model);
            check(
                is_made(&serial_number, "SERIAL-"),
                "serial number",
                &serial_number,
            );
            check(is_model_name(&firmware), "firmware", &firmware);
        }
        Some(Known::Interface) => unmade_interface(kind, payload, check),
        Some(Known::Neighbor) => {
            let Neighbor {
                management_addresses: _,
                protocol,
                local_port,
                chassis_id: _,
                port,
                name,
            } = decoded_or::<Neighbor>(kind, payload, check);
            let known = protocol.is_empty() || PROTOCOLS.contains(&protocol.as_str());
            check(known, "protocol", &protocol);
            if let Some(local) = &local_port {
                unmade_port(local, true, check);
            }
            if let Some(port) = &port {
                unmade_port(port, false, check);
            }
            check(is_made(&name, "neighbour-"), "neighbour's name", &name);
        }
        Some(Known::Forwarding | Known::Resolution) => unmade_entry(known, kind, payload, check),
        Some(Known::Vlan | Known::BridgePort | Known::AggregatePort | Known::SpanningTree) => {
            unmade_bridge(known, kind, payload, check);
        }
        Some(Known::Failure) => {
            let Failure {
                target: _,
                step,
                reason,
                answered: _,
            } = decoded_or::<Failure>(kind, payload, check);
            check(STEPS.contains(&step.as_str()), "step", &step);
            check(reason.is_empty(), "reason", &reason);
        }
        Some(Known::Reachable | Known::Address) => {}
        None => check(false, "kind", kind),
    }
}
