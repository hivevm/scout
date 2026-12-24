//! The recording of a real device: the observations a database of `scout serve` stores of it,
//! anonymized, as the test data of record of the domain modules (the spec's *Testing decisions*).
//!
//! A recording is a text file. Its header names its origin. Each observation follows as one line of
//! the bytes of its envelope, `scout.envelope.v1.Observation` with its payload, in hex, in the order
//! stored, below a comment that shows it decoded. Lines that start with `#` are comments.
//!
//! [`anonymize`] replaces every value that could name the device, its network, or its place, by a
//! made-up one, the same value by the same made-up one throughout, in the order the values first
//! appear:
//!
//! - a MAC by `02:00:00:00:00:01` on, locally administered, and an engine ID of the MAC format by
//!   the same enterprise and that MAC;
//! - an IPv4 address by `192.0.2.1` on and an IPv6 address by `2001:db8::1` on, the documentation
//!   ranges of RFC 5737 and RFC 3849; the unspecified addresses stay;
//! - the name of the scope by `lab`, the system name by `switch-1` on, a neighbour's name by
//!   `neighbour-1` on, and a serial number by `SERIAL-1` on;
//! - the name of an interface that has a MAC by `eth` and the number it ends in, so that the index
//!   and the number of a port stay as the device numbers them;
//! - an interface's description by `Uplink` where a neighbour is seen at it, by `Camera 1` on
//!   elsewhere.
//!
//! What names no place stays: the indexes, types, speeds, and states, the system's description and
//! object identifier, a neighbour's port where it is no MAC, and its description. A kind it does not
//! know, an identifier it does not know, and an engine ID of another format fail, so that nothing
//! passes it unread. [`suspicious`] reports what of a recording still looks like real data.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::net::address::v1::Address;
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
    v4: BTreeMap<Ipv4Addr, Ipv4Addr>,
    v6: BTreeMap<Ipv6Addr, Ipv6Addr>,
    systems: BTreeMap<String, String>,
    neighbours: BTreeMap<String, String>,
    serials: BTreeMap<String, String>,
    descriptions: BTreeMap<String, String>,
    cameras: usize,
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
    let together = digits.len() == text.len();
    let pairs = text.split([':', '-', ' ']).count();
    if digits.len() != 12 || !(together || pairs == 6 && text.len() == 17) {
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

impl Made {
    fn mac(&mut self, real: [u8; 6]) -> Result<[u8; 6], RecordingError> {
        made_up(&mut self.macs, &real, |n| {
            let [high, low] = u16::try_from(n)
                .map_err(|_| error("more MACs than a recording has room for"))?
                .to_be_bytes();
            Ok([0x02, 0, 0, 0, high, low])
        })
    }

    fn mac_of(&mut self, text: &str) -> Result<String, RecordingError> {
        let real = mac_bytes(text).ok_or_else(|| error(format!("not a MAC: {text:?}")))?;
        Ok(mac_text(self.mac(real)?))
    }

    fn address(&mut self, real: IpAddr) -> Result<IpAddr, RecordingError> {
        if real.is_unspecified() {
            return Ok(real);
        }
        match real {
            IpAddr::V4(v4) => made_up(&mut self.v4, &v4, |n| {
                u8::try_from(n)
                    .ok()
                    .filter(|&n| n < 255)
                    .map(|n| Ipv4Addr::new(192, 0, 2, n))
                    .ok_or_else(|| error("more IPv4 addresses than 192.0.2.0/24 holds"))
            })
            .map(IpAddr::V4),
            IpAddr::V6(v6) => made_up(&mut self.v6, &v6, |n| {
                let n = u16::try_from(n).map_err(|_| error("more IPv6 addresses than made up"))?;
                Ok(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, n))
            })
            .map(IpAddr::V6),
        }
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

    /// A segment of an observation's ID: an address or a MAC made up, any other kept.
    fn segment(&mut self, segment: &str) -> Result<String, RecordingError> {
        if segment.parse::<IpAddr>().is_ok() {
            self.address_of(segment)
        } else if mac_bytes(segment).is_some() {
            self.mac_of(segment)
        } else {
            Ok(segment.to_owned())
        }
    }

    fn description(&mut self, real: &str) -> String {
        if real.is_empty() {
            return String::new();
        }
        let cameras = &mut self.cameras;
        made_up(&mut self.descriptions, &real.to_owned(), |_| {
            *cameras += 1;
            Ok(format!("Camera {cameras}"))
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
            port_id::LOCAL | port_id::INTERFACE_INDEX if id.chars().all(|c| c.is_ascii_digit()) => {
                id.clone()
            }
            other if local => {
                return Err(error(format!("a local port not anonymized: {other}")));
            }
            _ => id.clone(),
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
        let chassis_id = if chassis_id.is_empty() {
            String::new()
        } else {
            self.mac_of(&chassis_id)?
        };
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

    fn failure(&mut self, failure: Failure) -> Result<Failure, RecordingError> {
        let Failure {
            target,
            step,
            reason,
            answered,
        } = failure;
        Ok(Failure {
            target: self.address_of(&target)?,
            step,
            reason,
            answered,
        })
    }

    fn payload(&mut self, kind: &str, payload: &[u8]) -> Result<Vec<u8>, RecordingError> {
        use core_model::kinds;
        fn decoded<M: Message + Default>(kind: &str, payload: &[u8]) -> Result<M, RecordingError> {
            M::decode(payload).map_err(|e| error(format!("a {kind} that does not decode: {e}")))
        }
        Ok(match kind {
            k if k == kinds::REACHABLE.0 => {
                let Reachable { address } = decoded(kind, payload)?;
                Reachable {
                    address: self.address_of(&address)?,
                }
                .encode_to_vec()
            }
            k if k == kinds::SYSTEM.0 => {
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
            k if k == kinds::COMPONENT.0 => {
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
            k if k == kinds::INTERFACE.0 => {
                self.interface(decoded(kind, payload)?)?.encode_to_vec()
            }
            k if k == kinds::NET_ADDRESS.0 => {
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
            k if k == kinds::NEIGHBOR.0 => self.neighbor(decoded(kind, payload)?)?.encode_to_vec(),
            k if k == kinds::FAILURE.0 => self.failure(decoded(kind, payload)?)?.encode_to_vec(),
            other => return Err(error(format!("a kind not anonymized: {other}"))),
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
        let Some(Kind {
            name: kind_name,
            version,
        }) = kind
        else {
            return Err(error(format!("an observation without a kind: {id}")));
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
                self.payload(kind_name, payload)?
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
        let neighbour = observation
            .kind
            .as_ref()
            .is_some_and(|k| k.name == core_model::kinds::NEIGHBOR.0);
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
    use core_model::kinds;
    let payload = observation.payload.as_slice();
    let kind = observation.kind.as_ref().map_or("", |k| k.name.as_str());
    let shown = match kind {
        _ if payload.is_empty() => Ok("(no entry)".to_owned()),
        k if k == kinds::REACHABLE.0 => Reachable::decode(payload).map(|p| format!("{p:?}")),
        k if k == kinds::SYSTEM.0 => System::decode(payload).map(|p| format!("{p:?}")),
        k if k == kinds::COMPONENT.0 => Component::decode(payload).map(|p| format!("{p:?}")),
        k if k == kinds::INTERFACE.0 => Interface::decode(payload).map(|p| format!("{p:?}")),
        k if k == kinds::NET_ADDRESS.0 => Address::decode(payload).map(|p| format!("{p:?}")),
        k if k == kinds::NEIGHBOR.0 => Neighbor::decode(payload).map(|p| format!("{p:?}")),
        k if k == kinds::FAILURE.0 => Failure::decode(payload).map(|p| format!("{p:?}")),
        _ => Ok(format!("{payload:?}")),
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
/// - a MAC, six pairs of hex digits apart by `:` or `-`, starts with `02:00:00`;
/// - a run of twelve or more hex digits with a letter among them, a MAC or an engine ID written
///   together, holds `020000`;
/// - an IPv4 address is `0.0.0.0` or in `192.0.2.0/24`, and an IPv6 address `::` or in
///   `2001:db8::/32`;
/// - the scope is `lab`, a system name `switch-<n>`, a neighbour's name `neighbour-<n>`, a serial
///   number `SERIAL-<n>`, an interface with a MAC is named `eth<n>`, and an interface's or a local
///   port's description is `Uplink`, `Uplink <n>`, or `Camera <n>`, each where set.
#[must_use]
pub fn suspicious(observations: &[Observation]) -> Vec<String> {
    let mut found = Vec::new();
    for observation in observations {
        let mut shown = observation.clone();
        shown.payload = Vec::new();
        let text = format!("{shown:?} {}", decoded(observation));
        for token in text.split(|c: char| !(c.is_ascii_hexdigit() || ":.-".contains(c))) {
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

/// Why a token of hex digits, `:`, `.`, and `-` looks like a real address, if it does.
fn real_looking(token: &str) -> Option<String> {
    let token = token.trim_matches(|c: char| ":.-".contains(c));
    for piece in token.split([':', '.', '-']) {
        if piece.len() >= 12
            && piece.chars().any(|c| c.is_ascii_alphabetic())
            && !piece.to_ascii_lowercase().contains("020000")
        {
            return Some(format!("hex digits {piece} not of a made-up MAC"));
        }
    }
    let mac_like = |sep: char| {
        let pairs: Vec<&str> = token.split(sep).collect();
        pairs.len() == 6
            && pairs
                .iter()
                .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()))
    };
    if mac_like(':') || mac_like('-') {
        let lower = token.to_ascii_lowercase().replace('-', ":");
        return (!lower.starts_with("02:00:00:")).then(|| format!("the MAC {token}"));
    }
    if let Ok(v4) = token.parse::<Ipv4Addr>() {
        let made = v4.is_unspecified() || v4.octets()[..3] == [192, 0, 2];
        return (!made).then(|| format!("the IPv4 address {token}"));
    }
    if token.matches(':').count() >= 2
        && let Ok(v6) = token.parse::<Ipv6Addr>()
    {
        let made = v6.is_unspecified() || v6.segments()[..2] == [0x2001, 0xdb8];
        return (!made).then(|| format!("the IPv6 address {token}"));
    }
    None
}

/// Why the names, serial numbers, and descriptions of an observation are not made up, if they
/// are not.
fn unmade(observation: &Observation) -> Vec<String> {
    use core_model::kinds;
    let mut found = Vec::new();
    let mut check = |ok: bool, what: &str, value: &str| {
        if !ok {
            found.push(format!("the {what} {value:?}"));
        }
    };
    let Observation {
        id: _,
        source: _,
        observed_at_ms: _,
        scope,
        subject,
        kind,
        complete: _,
        payload,
    } = observation;
    check(scope == SCOPE, "scope", scope);
    for Identifier { kind, value } in subject {
        match kind.as_str() {
            kinds::identifier::NAME => check(is_made(value, "switch-"), "name", value),
            kinds::identifier::SERIAL => check(is_made(value, "SERIAL-"), "serial", value),
            _ => {}
        }
    }
    let description = |d: &str| d == "Uplink" || is_made(d, "Uplink ") || is_made(d, "Camera ");
    let payload = payload.as_slice();
    let kind = kind
        .as_ref()
        .map_or("", |Kind { name, version: _ }| name.as_str());
    if kind == kinds::SYSTEM.0 {
        let System {
            name,
            description: _,
            object_id: _,
            uptime_centiseconds: _,
            services: _,
            vendor: _,
            model: _,
        } = System::decode(payload).unwrap_or_default();
        check(is_made(&name, "switch-"), "system name", &name);
    } else if kind == kinds::COMPONENT.0 {
        let Component {
            name: _,
            class: _,
            model: _,
            serial_number,
            firmware: _,
        } = Component::decode(payload).unwrap_or_default();
        check(
            is_made(&serial_number, "SERIAL-"),
            "serial number",
            &serial_number,
        );
    } else if kind == kinds::INTERFACE.0 {
        let Interface {
            index: _,
            name,
            r#type: _,
            mac,
            speed_bps: _,
            admin_state: _,
            oper_state: _,
            description: text,
        } = Interface::decode(payload).unwrap_or_default();
        check(mac.is_empty() || is_port_name(&name), "port name", &name);
        check(description(&text), "description", &text);
    } else if kind == kinds::NEIGHBOR.0 {
        let Neighbor {
            management_addresses: _,
            protocol: _,
            local_port,
            chassis_id: _,
            port: _,
            name,
        } = Neighbor::decode(payload).unwrap_or_default();
        check(is_made(&name, "neighbour-"), "neighbour's name", &name);
        let Port {
            id: _,
            id_type: _,
            description: local,
            number: _,
        } = local_port.unwrap_or_default();
        check(description(&local), "local port's description", &local);
    }
    found
}
