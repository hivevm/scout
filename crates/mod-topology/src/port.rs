//! Ports: a port as a report names it, resolved to an interface of its device where it can be.

use core_model::kinds::port_id;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::topology::neighbor::v1::Port as Reported;

/// One end's port: the interface it is, if known, and the name it is shown by.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PortRef {
    /// The index of the interface of its device; `None` where the report names no interface the
    /// device lists.
    pub interface: Option<u32>,
    /// The name it is shown by: the interface's name, or else what the report names it by.
    pub name: String,
}

/// What tells two ports of one device apart: the interface where it is known, else the name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum PortKey {
    Interface(u32),
    Name(String),
}

impl PortRef {
    pub(crate) fn key(&self) -> PortKey {
        self.interface
            .map_or_else(|| PortKey::Name(self.name.clone()), PortKey::Interface)
    }
}

/// Resolves a reported port against the interfaces of its device, by the type of its identifier.
/// Where no interface matches, the port keeps the name the report gives it, without an interface.
/// The number of a local port is never taken for an interface index.
pub(crate) fn resolve(reported: &Reported, interfaces: &[Interface]) -> PortRef {
    let id = reported.id.as_str();
    let by_name = || interfaces.iter().find(|i| !id.is_empty() && i.name == id);
    let by_index = || {
        id.parse::<u32>()
            .ok()
            .and_then(|index| interfaces.iter().find(|i| i.index == index))
    };
    let found = match reported.id_type.as_str() {
        port_id::INTERFACE_INDEX => by_index(),
        port_id::INTERFACE_NAME => by_name(),
        port_id::MAC => interfaces
            .iter()
            .find(|i| !i.mac.is_empty() && i.mac.eq_ignore_ascii_case(id)),
        port_id::LOCAL => by_name().or_else(by_index),
        _ => None,
    };
    found.map_or_else(
        || PortRef {
            interface: None,
            name: shown(reported),
        },
        |interface| PortRef {
            interface: Some(interface.index),
            name: interface.name.clone(),
        },
    )
}

/// The name of a port no interface matches: its description where its identifier is a MAC
/// address or empty, else its identifier.
fn shown(reported: &Reported) -> String {
    let is_mac = reported.id_type == port_id::MAC || looks_like_mac(&reported.id);
    if (is_mac || reported.id.is_empty()) && !reported.description.is_empty() {
        reported.description.clone()
    } else {
        reported.id.clone()
    }
}

/// Whether a text is six hexadecimal pairs separated by colons or hyphens.
pub(crate) fn looks_like_mac(text: &str) -> bool {
    let pairs: Vec<&str> = text.split([':', '-']).collect();
    pairs.len() == 6
        && pairs
            .iter()
            .all(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_hexdigit()))
}
