//! The JSON forms of what the API lists, and the parsing of what it is sent. The shapes are the
//! adapter's own (API-rest-on-axum-with-tokens, *Latitude*); its tests pin them.

use std::net::IpAddr;

use core_app::{DefineError, ScopedLink, Token, is_valid_name};
use core_model::topology::{End, EndDevice, PortRef, State};
use core_model::{AddressRange, Device, Identifier, Scope};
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
        addresses,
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
        "addresses": addresses,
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
        "name": scope.name,
        "ranges": scope.ranges.iter().map(range_text).collect::<Vec<_>>(),
        "exclusions": scope.exclusions.iter().map(range_text).collect::<Vec<_>>(),
        "hop_limit": scope.hop_limit,
    })
}

/// A token without its secret, which no listing shows (§9).
pub(crate) fn token(token: &Token) -> Value {
    json!({ "name": token.name, "role": token.role.name(), "revoked": token.revoked })
}

/// A range from a single address, `first-last`, or a prefix `address/length`.
fn parse_range(text: &str) -> Result<AddressRange, String> {
    let invalid = || format!("{text:?} is no address, range, or prefix");
    let address = |s: &str| s.trim().parse::<IpAddr>().map_err(|_| invalid());
    if let Some((first, last)) = text.split_once('-') {
        return AddressRange::new(address(first)?, address(last)?).ok_or_else(invalid);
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
    AddressRange::new(ip(first), ip(last)).ok_or_else(invalid)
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
    Ok(Scope {
        name: name.to_owned(),
        ranges: ranges(body, "ranges")?,
        exclusions: ranges(body, "exclusions")?,
        hop_limit,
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
    pub(crate) scope: String,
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
    // A device identifier holds its scope before a `/`: the rule of a scope defined by name.
    if !is_valid_name(scope) {
        return Err(DefineError::InvalidName.to_string());
    }
    let merge = match field(body, "action").and_then(Value::as_str) {
        Some("merge") => true,
        Some("split") => false,
        _ => return Err("action must be merge or split".into()),
    };
    Ok(Correction {
        scope: scope.to_owned(),
        merge,
        first: side(body, "first")?,
        second: side(body, "second")?,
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
}
