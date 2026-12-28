//! The topology as the core and its adapters name it: the links between devices and placeholders,
//! the placeholders, the ports of the devices that report, and the loop hints
//! (ARC-topology-derives-after-the-inventory §1), and the latest location of each endpoint with
//! its moves (ARC-moves-kept-by-the-topology §1, §4). The rules that derive it stand in
//! `mod-topology`.

use crate::kinds::identifier;
use crate::{DeviceId, Identifier};

/// What the topology derived for one scope.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Topology {
    /// The links, in the order they were first reported, then the links of endpoints that
    /// forwarding entries derive, in the order of their first entry, then the links set by hand
    /// that join none of them, in the order of time.
    pub links: Vec<Link>,
    /// The neighbours no device matches, as the reports name them.
    pub placeholders: Vec<Placeholder>,
    /// The ports of the devices that report, as their reports name them.
    pub ports: Vec<Port>,
    /// The links a device reports to itself.
    pub loops: Vec<Loop>,
    /// The latest location of each device that a derived link of an endpoint placed, by the
    /// identifier of the device (ARC-moves-kept-by-the-topology §1, §2).
    pub locations: Vec<Location>,
    /// The moves, the earlier ones first, in the order recorded (ARC-moves-kept-by-the-topology
    /// §3, §4).
    pub moves: Vec<Move>,
}

/// The device at one end of a link: a device of the inventory, or a placeholder.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EndDevice {
    /// A device of the inventory, or the identifier an end set by hand names where no device holds
    /// it.
    Known(DeviceId),
    /// A placeholder, by its identifier.
    Placeholder(String),
}

/// One end of a link: a device or a placeholder, and its port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct End {
    /// The device or placeholder.
    pub device: EndDevice,
    /// Its port.
    pub port: PortRef,
}

/// One end's port: the interface it is, if known, and the name it is shown by.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PortRef {
    /// The index of the interface of its device; `None` where the report names no interface the
    /// device lists.
    pub interface: Option<u32>,
    /// The name it is shown by: the interface's name, or else what the report names it by.
    pub name: String,
}

/// How far a link is to be trusted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Both ends report it.
    Confirmed,
    /// One end reports it, and the other does not contradict it.
    OneSided,
    /// The other end reports something else at its port, or the reporting device at another.
    Conflict,
    /// A device at one end is silent: the latest failure list of each of its addresses says it did
    /// not answer. The link is kept.
    Stale,
    /// An operator set it by hand (ARC-hand-set-links-are-corrections). No silent device changes
    /// it.
    ByHand,
    /// It rests on forwarding entries alone (ARC-links-derived-from-forwarding-tables §1). It is
    /// never confirmed, one-sided, or in conflict; at a silent device it is stale.
    Derived,
}

/// A connection between two ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// Its two ends, the one reported first first; of a link set by hand, the first end of its
    /// correction.
    pub ends: [End; 2],
    /// Its state.
    pub state: State,
    /// The observations it rests on.
    pub evidence: Vec<String>,
    /// The port names its reports gave that resolve to no interface, where another of its reports
    /// names the interface.
    pub port_hints: Vec<PortHint>,
}

/// A port hint: a port name that one device's report gives the other device's end of a link, which
/// resolves to no interface of that device, while another report of the link names the interface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortHint {
    /// The device.
    pub device: DeviceId,
    /// The port name the report gave.
    pub name: String,
}

/// A device known only from the reports of its neighbours.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placeholder {
    /// Its identifier: the kind and the value of one of its identifiers, joined by `:`. It is the
    /// first of them that no placeholder founded earlier took: a chassis ID, then an address, then
    /// a name, and within one kind the value that sorts first as text
    /// (API-devices-merge-by-identifier-strength §22).
    pub id: String,
    /// What the reports name it by.
    pub identifiers: Vec<Identifier>,
}

/// The identifier of a placeholder, `<kind>:<value>`, written from the kind and the value of
/// the identifier that names it. It writes the value of an address in the address's canonical
/// form (API-devices-merge-by-identifier-strength §21, ARC-hand-set-links-are-corrections §4).
/// A report, an end set by hand, and the filter of the links name a placeholder by it alike.
#[must_use]
pub fn placeholder_id(kind: &str, value: &str) -> String {
    let value = if kind == identifier::ADDRESS {
        identifier::canonical(value)
    } else {
        value.to_owned()
    };
    format!("{kind}:{value}")
}

/// A port of a device, as its reports name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    /// The device.
    pub device: DeviceId,
    /// The port.
    pub port: PortRef,
    /// Its description: the one the inventory lists for its interface, else the one its report
    /// gives.
    pub description: String,
    /// Whether it is a shared port: more than one neighbour that the system tells apart, each a
    /// device or a placeholder, sits behind it. A report whose neighbour is left with no
    /// identifier adds no neighbour (API-devices-merge-by-identifier-strength §21), and the
    /// reports that find the same placeholder add it once
    /// (API-devices-merge-by-identifier-strength §22).
    pub shared: bool,
}

/// A loop hint: a device that reports itself as its neighbour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loop {
    /// The device.
    pub device: DeviceId,
    /// The two ports of the link.
    pub ports: [PortRef; 2],
    /// The observations it rests on.
    pub evidence: Vec<String>,
}

/// Where a link of an endpoint places it: a port of a forwarding device, its VLAN, and the
/// addresses resolved to it (ARC-moves-kept-by-the-topology §1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// The forwarding device.
    pub switch: DeviceId,
    /// Its port.
    pub port: PortRef,
    /// The VLAN the entries that place it name, where they name one; else none.
    pub vlan: Option<u32>,
    /// The addresses resolved to the endpoint's MAC addresses, sorted as text. A latest location
    /// keeps each one it held while its forwarding device and port stay.
    pub addresses: Vec<String>,
}

/// The latest location of a device: where a link of it placed it last
/// (ARC-moves-kept-by-the-topology §1, §2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Location {
    /// The device.
    pub device: DeviceId,
    /// Where it is.
    pub place: Place,
    /// When it was first seen at this port of this forwarding device, in milliseconds since the
    /// Unix epoch: the earliest `observed_at_ms` of the entries that placed it there.
    pub first_seen_ms: i64,
    /// The forwarding entries that place it, of the last derivation that placed it.
    pub evidence: Vec<String>,
    /// Whether a link places the device there now; left otherwise.
    pub placed: bool,
    /// When a derivation first stored it as left, by the repository's clock, in milliseconds
    /// since the Unix epoch; none while it is placed. The repository sets it, not the topology.
    pub left_ms: Option<i64>,
}

/// A move of a device from its latest location to another (ARC-moves-kept-by-the-topology §3,
/// §4).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Move {
    /// The device.
    pub device: DeviceId,
    /// Where its latest location was.
    pub before: Place,
    /// Where it is now.
    pub after: Place,
    /// Its time: the earliest `observed_at_ms` of the observations that show what differs.
    pub at_ms: i64,
    /// Those observations: the forwarding entries of the new port or VLAN, or the resolution
    /// entries of the new addresses.
    pub evidence: Vec<String>,
}
