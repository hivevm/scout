//! The JSON forms of what the API lists, and the parsing of what it is sent. The shapes are the
//! adapter's own (API-rest-on-axum-with-tokens, *Latitude*); its tests pin them.

use std::net::IpAddr;

use core_app::{Fault, RunStatus, ScopedLink, ScopedLocation, ScopedMove, Token};
use core_model::bridge::trunk;
use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
use core_model::topology::{End, EndDevice, Place, PortRef, State};
use core_model::{AddressRange, Aggregate, Device, Identifier, Name, Scope};
use serde_json::{Map, Value, json};

fn identifiers(ids: &[Identifier]) -> Value {
    ids.iter()
        .map(|id| json!({ "kind": id.kind, "value": id.value }))
        .collect()
}

/// A device with every field of the model.
pub(crate) fn device(device: &Device) -> Value {
    let Device {
        id,
        aliases,
        first_seen_ms,
        scope,
        identifiers: ids,
        vendor,
        model,
        device_type,
        serial_numbers,
        firmware,
        components,
        interfaces,
        vlans,
        bridge_ports,
        aggregates,
        spanning_tree,
        addresses,
        resolved,
        address_history,
        evidence,
        merges,
        conflicts,
    } = device;
    json!({
        "id": id.0,
        "aliases": aliases.iter().map(|a| json!({
            "id": a.id.0,
            "first_seen_ms": a.first_seen_ms,
            "evidence": a.evidence,
        })).collect::<Vec<_>>(),
        "first_seen_ms": first_seen_ms,
        "scope": scope,
        "identifiers": identifiers(ids),
        "vendor": vendor,
        "model": model,
        "type": device_type,
        "serial_numbers": serial_numbers,
        "firmware": firmware,
        "components": components.iter().map(|c| json!({
            "name": c.name,
            "class": c.class,
            "model": c.model,
            "serial_number": c.serial_number,
            "firmware": c.firmware,
        })).collect::<Vec<_>>(),
        "interfaces": interfaces.iter().map(|i| json!({
            "index": i.index,
            "name": i.name,
            "type": i.r#type,
            "mac": i.mac,
            "speed_bps": i.speed_bps,
            "admin_state": i.admin_state,
            "oper_state": i.oper_state,
            "description": i.description,
        })).collect::<Vec<_>>(),
        "vlans": vlans.iter().map(|v| json!({
            "vlan": v.vlan,
            "name": v.name,
            "status": v.status,
        })).collect::<Vec<_>>(),
        "bridge_ports": bridge_ports.iter().map(|p| json!({
            "bridge_port": p.bridge_port,
            "interface_index": p.interface_index,
            "tagged": p.tagged,
            "untagged": p.untagged,
            "native_vlan": p.native_vlan,
            "state": p.state,
            "trunk": trunk(p).is_some(),
        })).collect::<Vec<_>>(),
        "aggregates": aggregates.iter().map(aggregate).collect::<Vec<_>>(),
        "spanning_tree": spanning_tree.as_ref().map(tree),
        "addresses": addresses,
        "resolved": resolved.iter().map(|r| json!({
            "address": r.address,
            "mac": r.mac,
            "evidence": r.evidence,
        })).collect::<Vec<_>>(),
        "address_history": address_history.iter().map(|a| json!({
            "address": a.address,
            "first_seen_ms": a.first_seen_ms,
            "last_seen_ms": a.last_seen_ms,
        })).collect::<Vec<_>>(),
        "evidence": evidence,
        "merges": merges.iter().map(|m| json!({
            "by": m.by.as_ref().map(|id| json!({ "kind": id.kind, "value": id.value })),
            "held": identifiers(&m.held),
            "joined": identifiers(&m.joined),
            "evidence": m.evidence,
            "by_hand": m.by_hand,
        })).collect::<Vec<_>>(),
        "conflicts": conflicts.iter().map(|c| json!({
            "identifier": { "kind": c.identifier.kind, "value": c.identifier.value },
            "other": c.other.0,
            "evidence": c.evidence,
        })).collect::<Vec<_>>(),
    })
}

/// An aggregate of a device, by its interface index, with its member ports and their partner
/// systems (API-bridge-and-resolution-entries §36).
fn aggregate(aggregate: &Aggregate) -> Value {
    json!({
        "index": aggregate.index,
        "ports": aggregate.ports.iter().map(|p| json!({
            "interface_index": p.interface_index,
            "partner_system": p.partner_system,
        })).collect::<Vec<_>>(),
    })
}

/// The spanning tree of a device, with its root and the port and interface toward it
/// (API-bridge-and-resolution-entries §36).
fn tree(tree: &SpanningTree) -> Value {
    json!({
        "version": tree.version,
        "priority": tree.priority,
        "root_priority": tree.root_priority,
        "root_mac": tree.root_mac,
        "root_cost": tree.root_cost,
        "root_port": tree.root_port,
        "root_interface_index": tree.root_interface_index,
    })
}

fn port(port: &PortRef) -> Value {
    json!({ "interface": port.interface, "name": port.name })
}

fn end(end: &End) -> Value {
    let (key, id) = match &end.device {
        EndDevice::Known(id) => ("device", id.0.as_str()),
        EndDevice::Placeholder(id) => ("placeholder", id.as_str()),
    };
    json!({ key: id, "port": port(&end.port) })
}

fn state(state: State) -> &'static str {
    match state {
        State::Confirmed => "confirmed",
        State::OneSided => "one-sided",
        State::Conflict => "conflict",
        State::Stale => "stale",
        State::ByHand => "by-hand",
        State::Derived => "derived",
    }
}

/// A link with its scope (§11), its state, and its evidence.
pub(crate) fn link(scoped: &ScopedLink) -> Value {
    let link = &scoped.link;
    json!({
        "scope": scoped.scope,
        "ends": link.ends.iter().map(end).collect::<Vec<_>>(),
        "state": state(link.state),
        "evidence": link.evidence,
        "port_hints": link.port_hints.iter().map(|h| json!({
            "device": h.device.0,
            "name": h.name,
        })).collect::<Vec<_>>(),
    })
}

/// Where a device is: the forwarding device, its port, the VLAN or `null`, and the addresses.
fn place(place: &Place) -> Value {
    json!({
        "switch": place.switch.0,
        "port": port(&place.port),
        "vlan": place.vlan,
        "addresses": place.addresses,
    })
}

/// A latest location with its scope, whether it is placed, and when it was left, or `null`
/// (ARC-moves-kept-by-the-topology §9).
pub(crate) fn location(scoped: &ScopedLocation) -> Value {
    let location = &scoped.location;
    json!({
        "scope": scoped.scope,
        "device": location.device.0,
        "place": place(&location.place),
        "first_seen_ms": location.first_seen_ms,
        "evidence": location.evidence,
        "placed": location.placed,
        "left_ms": location.left_ms,
    })
}

/// A move with its scope, its device, both locations, its time, and its evidence
/// (ARC-moves-kept-by-the-topology §9).
pub(crate) fn moved(scoped: &ScopedMove) -> Value {
    let moved = &scoped.moved;
    json!({
        "scope": scoped.scope,
        "device": moved.device.0,
        "before": place(&moved.before),
        "after": place(&moved.after),
        "at_ms": moved.at_ms,
        "evidence": moved.evidence,
    })
}

fn range_text(range: &AddressRange) -> String {
    if range.first() == range.last() {
        range.first().to_string()
    } else {
        format!("{}-{}", range.first(), range.last())
    }
}

/// A scope, its ranges as `first-last` or a single address.
pub(crate) fn scope(scope: &Scope) -> Value {
    json!({
        "name": scope.name.as_str(),
        "ranges": scope.ranges.iter().map(range_text).collect::<Vec<_>>(),
        "exclusions": scope.exclusions.iter().map(range_text).collect::<Vec<_>>(),
        "hop_limit": scope.hop_limit,
    })
}

/// A token without its secret, which no listing shows (§9).
pub(crate) fn token(token: &Token) -> Value {
    json!({ "name": token.name.as_str(), "role": token.role.name(), "revoked": token.revoked })
}

/// A range from a single address, `first-last`, or a prefix `address/length`. A range of IPv6
/// with one end in the IPv4-mapped block is refused by a message that names the block.
fn parse_range(text: &str) -> Result<AddressRange, String> {
    let invalid = || format!("{text:?} is no address, range, or prefix");
    let address = |s: &str| s.trim().parse::<IpAddr>().map_err(|_| invalid());
    let range = |first: IpAddr, last: IpAddr| {
        AddressRange::new(first, last).ok_or_else(|| {
            if AddressRange::touches_the_mapped_block(first, last) {
                format!(
                    "{text:?} touches the IPv4-mapped block ::ffff:0:0/96; write its IPv4 range"
                )
            } else {
                invalid()
            }
        })
    };
    if let Some((first, last)) = text.split_once('-') {
        return range(address(first)?, address(last)?);
    }
    let Some((base, length)) = text.split_once('/') else {
        let one = address(text)?;
        return AddressRange::new(one, one).ok_or_else(invalid);
    };
    let base = address(base)?;
    let length: u32 = length.parse().map_err(|_| invalid())?;
    let (bits, width) = match base {
        IpAddr::V4(v4) => (u128::from(v4.to_bits()), 32),
        IpAddr::V6(v6) => (v6.to_bits(), 128),
    };
    if length > width {
        return Err(invalid());
    }
    let host = u128::MAX.checked_shr(128 - (width - length)).unwrap_or(0);
    let (first, last) = (bits & !host, bits | host);
    let ip = |n: u128| match base {
        IpAddr::V4(_) => IpAddr::V4(u32::try_from(n).unwrap_or(u32::MAX).into()),
        IpAddr::V6(_) => IpAddr::V6(n.into()),
    };
    range(ip(first), ip(last))
}

fn field<'a>(body: &'a Map<String, Value>, name: &str) -> Option<&'a Value> {
    body.get(name).filter(|value| !value.is_null())
}

fn ranges(body: &Map<String, Value>, name: &str) -> Result<Vec<AddressRange>, String> {
    let Some(value) = field(body, name) else {
        return Ok(Vec::new());
    };
    value
        .as_array()
        .ok_or_else(|| format!("{name} must be a list of strings"))?
        .iter()
        .map(|item| {
            item.as_str()
                .ok_or_else(|| format!("{name} must be a list of strings"))
                .and_then(parse_range)
        })
        .collect()
}

/// The name of a scope, or the rule it breaks. A device identifier holds its scope before a `/`,
/// so the scope a correction or a link names keeps the rule of a scope defined by name.
fn scope_name(text: &str) -> Result<Name, String> {
    Name::new(text).map_err(|e| format!("a scope's name {e}"))
}

/// The scope of the given name from a body `{"ranges": [..], "exclusions": [..], "hop_limit": n}`.
pub(crate) fn parse_scope(name: &str, body: &Value) -> Result<Scope, String> {
    let body = body.as_object().ok_or("the body must be an object")?;
    let hop_limit = match field(body, "hop_limit") {
        None => 0,
        Some(value) => value
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or("hop_limit must be a whole number")?,
    };
    let (ranges, exclusions) = (ranges(body, "ranges")?, ranges(body, "exclusions")?);
    Ok(Scope {
        name: scope_name(name)?,
        ranges,
        exclusions,
        hop_limit,
    })
}

/// The scope and the start ranges of a run from a body `{"scope": s, "start": [..]}`; without
/// `start`, the run starts from the scope's allowed ranges.
pub(crate) fn parse_run(body: &Value) -> Result<(String, Option<Vec<AddressRange>>), String> {
    let body = body.as_object().ok_or("the body must be an object")?;
    let scope = field(body, "scope")
        .and_then(Value::as_str)
        .ok_or("scope must be a string")?
        .to_owned();
    let start = field(body, "start")
        .is_some()
        .then(|| ranges(body, "start"))
        .transpose()?;
    Ok((scope, start))
}

/// How far a run has come: its targets done, open, and failed, and the credentials of its scope
/// that did not open, each by its name and scope alone.
pub(crate) fn run(status: &RunStatus) -> Value {
    json!({
        "id": status.id,
        "scope": status.scope,
        "state": if status.completed { "completed" } else { "running" },
        "done": status.done,
        "open": status.open,
        "failed": status.failed.iter().map(|f| json!({
            "target": f.target,
            "step": f.step,
            "reason": f.reason,
            "fault": match f.fault {
                Fault::Target => "target",
                Fault::Server => "server",
            },
        })).collect::<Vec<_>>(),
        "credentials_not_opened": status.unopened.iter().map(|(name, scope)| {
            json!({ "name": name, "scope": scope })
        }).collect::<Vec<_>>(),
    })
}

/// One side of a correction: the identifiers it names and the devices it names.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Side {
    pub(crate) identifiers: Vec<(String, String)>,
    pub(crate) devices: Vec<String>,
}

/// A correction as it is sent: its scope, whether it merges, and its two sides.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Correction {
    pub(crate) scope: Name,
    pub(crate) merge: bool,
    pub(crate) first: Side,
    pub(crate) second: Side,
}

fn strings(value: &Value, what: &str) -> Result<Vec<String>, String> {
    value
        .as_array()
        .ok_or_else(|| format!("{what} must be a list of strings"))?
        .iter()
        .map(|item| {
            item.as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| format!("{what} must be a list of strings"))
        })
        .collect()
}

fn side(body: &Map<String, Value>, name: &str) -> Result<Side, String> {
    let side = field(body, name)
        .and_then(Value::as_object)
        .ok_or_else(|| format!("{name} must be an object"))?;
    let mut parsed = Side::default();
    if let Some(ids) = field(side, "identifiers") {
        for id in ids.as_array().ok_or("identifiers must be a list")? {
            let pair = |key| {
                id.get(key)
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
            };
            let (Some(kind), Some(value)) = (pair("kind"), pair("value")) else {
                return Err("each identifier needs a kind and a value".into());
            };
            parsed.identifiers.push((kind.to_owned(), value.to_owned()));
        }
    }
    if let Some(devices) = field(side, "devices") {
        parsed.devices = strings(devices, "devices")?;
    }
    if parsed.identifiers.is_empty() && parsed.devices.is_empty() {
        return Err(format!("{name} names no identifier and no device"));
    }
    Ok(parsed)
}

/// A correction from a body `{"scope": s, "action": "merge" | "split", "first": side,
/// "second": side}`, each side `{"identifiers": [{"kind": k, "value": v}], "devices": [id]}`.
pub(crate) fn parse_correction(body: &Value) -> Result<Correction, String> {
    let body = body.as_object().ok_or("the body must be an object")?;
    let scope = field(body, "scope")
        .and_then(Value::as_str)
        .ok_or("scope must be a name")?;
    let scope = scope_name(scope)?;
    let merge = match field(body, "action").and_then(Value::as_str) {
        Some("merge") => true,
        Some("split") => false,
        _ => return Err("action must be merge or split".into()),
    };
    Ok(Correction {
        scope,
        merge,
        first: side(body, "first")?,
        second: side(body, "second")?,
    })
}

/// What an end set by hand ends at.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Holder {
    /// A device, by its identifier or an alias.
    Device(String),
    /// A placeholder, by its identifier.
    Placeholder(String),
}

/// One end of a link set by hand: a device or a placeholder, and a port by its interface index,
/// 0 for none, and its name.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct LinkEnd {
    pub(crate) holder: Holder,
    pub(crate) interface: u32,
    pub(crate) name: String,
}

/// A link set by hand as it is sent: its scope and its two ends.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct LinkByHand {
    pub(crate) scope: Name,
    pub(crate) ends: [LinkEnd; 2],
}

fn link_end(end: &Value) -> Result<LinkEnd, String> {
    let end = end.as_object().ok_or("each end must be an object")?;
    let text = |name: &str| field(end, name).map(|v| v.as_str().filter(|s| !s.is_empty()));
    let holder = match (text("device"), text("placeholder")) {
        (Some(Some(id)), None) => Holder::Device(id.to_owned()),
        (None, Some(Some(id))) => Holder::Placeholder(id.to_owned()),
        _ => return Err("each end must name a device or a placeholder".into()),
    };
    let port = field(end, "port")
        .and_then(Value::as_object)
        .ok_or("each end must name a port")?;
    let interface = match field(port, "interface") {
        None => 0,
        Some(value) => value
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or("interface must be a whole number")?,
    };
    let name = match field(port, "name") {
        None => String::new(),
        Some(value) => value.as_str().ok_or("name must be a string")?.to_owned(),
    };
    if interface == 0 && name.is_empty() {
        return Err("a port needs an interface or a name".into());
    }
    Ok(LinkEnd {
        holder,
        interface,
        name,
    })
}

/// A link set by hand from a body `{"scope": s, "ends": [end, end]}`, each end
/// `{"device": id}` or `{"placeholder": id}` with `"port": {"interface": n, "name": s}`.
pub(crate) fn parse_link(body: &Value) -> Result<LinkByHand, String> {
    let body = body.as_object().ok_or("the body must be an object")?;
    let scope = field(body, "scope")
        .and_then(Value::as_str)
        .ok_or("scope must be a name")?;
    let scope = scope_name(scope)?;
    let ends = field(body, "ends")
        .and_then(Value::as_array)
        .filter(|ends| ends.len() == 2)
        .ok_or("ends must be a list of two ends")?;
    Ok(LinkByHand {
        scope,
        ends: [link_end(&ends[0])?, link_end(&ends[1])?],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(text: &str) -> (String, String) {
        let range = parse_range(text).unwrap();
        (range.first().to_string(), range.last().to_string())
    }

    #[test]
    fn a_range_is_an_address_a_span_or_a_prefix() {
        assert_eq!(range("192.0.2.7"), ("192.0.2.7".into(), "192.0.2.7".into()));
        assert_eq!(
            range("192.0.2.1-192.0.2.9"),
            ("192.0.2.1".into(), "192.0.2.9".into())
        );
        assert_eq!(
            range("10.1.2.3/16"),
            ("10.1.0.0".into(), "10.1.255.255".into())
        );
        assert_eq!(
            range("2001:db8::/112"),
            ("2001:db8::".into(), "2001:db8::ffff".into())
        );
        assert_eq!(
            range("0.0.0.0/0"),
            ("0.0.0.0".into(), "255.255.255.255".into())
        );
        assert_eq!(range("10.0.0.1/32"), ("10.0.0.1".into(), "10.0.0.1".into()));
        for bad in ["10.0.0.0/33", "10.0.0.9-10.0.0.1", "x", "10.0.0.1-::1"] {
            assert!(parse_range(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_range_with_one_end_in_the_ipv4_mapped_block_is_refused_naming_the_block() {
        for text in ["::/80", "::ffff:0.0.0.5-::1:0:0:0", "::8000:0:0/81"] {
            let message = parse_range(text).unwrap_err();
            assert_eq!(
                message,
                format!(
                    "{text:?} touches the IPv4-mapped block ::ffff:0:0/96; write its IPv4 range"
                ),
            );
        }
        for text in ["10.0.0.1-::1", "::2-::1", "::ffff:0.0.0.9-::ffff:0.0.0.1"] {
            let message = parse_range(text).unwrap_err();
            assert_eq!(message, format!("{text:?} is no address, range, or prefix"));
        }
    }
}
