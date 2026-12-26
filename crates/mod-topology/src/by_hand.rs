//! Links set by hand: the `topology.correction/1` observations of a scope, each a link that wins at
//! its ports over the links the reports derive (ARC-hand-set-links-are-corrections).

use std::collections::{HashMap, HashSet};

use core_model::kinds;
use core_model::schema::topology::correction::v1::{Correction, End as Named, correction::Action};
use core_model::topology::{End, EndDevice, PortRef};
use core_model::{Device, DeviceId, Identifier, Lookup, Observation};
use prost::Message;

use crate::port::key;
use crate::{EndKey, placeholder_id};

/// A link set by hand, its ends resolved against the devices.
pub(crate) struct ByHand {
    pub(crate) ends: [End; 2],
    pub(crate) keys: [EndKey; 2],
    /// The correction it rests on.
    pub(crate) correction: String,
}

/// The links set by hand that count, in the order of time (§3).
///
/// Of the corrections of one subject, the latest by time, then by identifier, counts; one whose
/// action is unspecified counts for nothing. Of two that count and share a port, the later counts,
/// and the earlier does not, even where a still later one overrules the later in turn. A correction
/// whose two ends resolve to the same port names no link.
pub(crate) fn read(observations: &[Observation], devices: &Lookup<'_>) -> Vec<ByHand> {
    let mut latest: HashMap<&[Identifier], (i64, &str, Correction)> = HashMap::new();
    for observation in observations.iter().filter(|o| o.is(kinds::LINK_CORRECTION)) {
        let Ok(correction) = Correction::decode(observation.payload.as_slice()) else {
            continue;
        };
        if correction.action() != Action::Set {
            continue;
        }
        let at = (observation.observed_at_ms, observation.id.as_str());
        let later = latest
            .get(observation.subject.as_slice())
            .is_none_or(|(ms, id, _)| (*ms, *id) <= at);
        if later {
            latest.insert(&observation.subject, (at.0, at.1, correction));
        }
    }
    let mut counting: Vec<_> = latest.into_values().collect();
    counting.sort_by(|x, y| (y.0, y.1).cmp(&(x.0, x.1)));
    let mut taken: HashSet<EndKey> = HashSet::new();
    let mut links = Vec::new();
    for (_, id, correction) in counting {
        let (Some(first), Some(second)) = (&correction.first, &correction.second) else {
            continue;
        };
        let (Some(first), Some(second)) = (end(first, devices), end(second, devices)) else {
            continue;
        };
        let keys = [&first, &second].map(|e| (e.device.clone(), key(&e.port)));
        if keys[0] == keys[1] {
            continue;
        }
        let shared = keys.iter().any(|k| taken.contains(k));
        taken.extend(keys.iter().cloned());
        if shared {
            continue;
        }
        links.push(ByHand {
            ends: [first, second],
            keys,
            correction: id.to_owned(),
        });
    }
    links.reverse();
    links
}

/// The device an end names: the one that holds its device identifier as its own or as an alias,
/// or the one the identifier of its placeholder names, given as its kind and value. A placeholder
/// of an address that names no device as written names the device of the address in its canonical
/// form. A placeholder without a `:` names no device.
fn device_of<'a>(
    named: &Named,
    placeholder: Option<(&str, &str)>,
    devices: &Lookup<'a>,
) -> Option<&'a Device> {
    if named.device.is_empty() {
        let (kind, value) = placeholder?;
        devices.device(&[Identifier::of(kind, value)]).or_else(|| {
            (kind == kinds::identifier::ADDRESS)
                .then(|| kinds::identifier::canonical(value))
                .and_then(|canonical| devices.device(&[Identifier::of(kind, &canonical)]))
        })
    } else {
        devices.devices().iter().find(|d| {
            d.id.0 == named.device || d.aliases.iter().any(|alias| alias.id.0 == named.device)
        })
    }
}

/// An end resolved: at the device that holds it, else as named, a placeholder of an address in
/// the address's canonical form, as a report names it (§4, API-devices-merge-by-identifier-strength
/// §21), with its port resolved to an interface of that device by its index, else by its name
/// (§4). `None` where it names neither a device nor a placeholder.
///
/// It splits the identifier of a placeholder once, at its first `:`, into its kind and value. A
/// placeholder without a `:` names no device and stays as named.
fn end(named: &Named, devices: &Lookup<'_>) -> Option<End> {
    if named.device.is_empty() && named.placeholder.is_empty() {
        return None;
    }
    let placeholder = named.placeholder.split_once(':');
    let found = device_of(named, placeholder, devices);
    let device = match found {
        Some(device) => EndDevice::Known(device.id.clone()),
        None if named.device.is_empty() => EndDevice::Placeholder(placeholder.map_or_else(
            || named.placeholder.clone(),
            |(kind, value)| placeholder_id(kind, value),
        )),
        None => EndDevice::Known(DeviceId(named.device.clone())),
    };
    let port = named.port.clone().unwrap_or_default();
    let interfaces = found.map_or(&[][..], |d| d.interfaces.as_slice());
    let interface = interfaces
        .iter()
        .find(|i| port.interface != 0 && i.index == port.interface)
        .or_else(|| {
            interfaces
                .iter()
                .find(|i| !port.name.is_empty() && i.name == port.name)
        });
    let port = match interface {
        Some(interface) => PortRef {
            interface: Some(interface.index),
            name: interface.name.clone(),
        },
        None if port.name.is_empty() => PortRef {
            interface: None,
            name: port.interface.to_string(),
        },
        None => PortRef {
            interface: None,
            name: port.name,
        },
    };
    Some(End { device, port })
}
