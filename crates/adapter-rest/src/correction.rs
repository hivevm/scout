//! A merge or a split by hand as one `inventory.correction/1` observation, whose subject is formed
//! so that a split of the same two sides undoes a merge (API-rest-on-axum-with-tokens §12).

use core_model::schema::inventory::correction::v1::{Correction as Payload, correction::Action};
use core_model::{Identifier, Kind, Observation, Source, kinds};
use prost::Message;

use crate::json::{Correction, Side};

/// The identifier kind by which a subject names a device of a side, as `inventory.correction/1`
/// states.
const DEVICE: &str = "device";

/// A side as the items of its subject, sorted and each once: its identifiers, and each device as
/// an identifier of kind `device`.
fn items(side: &Side) -> Vec<(String, String)> {
    let mut items: Vec<_> = side
        .identifiers
        .iter()
        .cloned()
        .chain(side.devices.iter().map(|d| (DEVICE.to_owned(), d.clone())))
        .collect();
    items.sort();
    items.dedup();
    items
}

fn identifiers(pairs: impl IntoIterator<Item = (String, String)>) -> Vec<Identifier> {
    pairs
        .into_iter()
        .map(|(kind, value)| Identifier { kind, value })
        .collect()
}

/// The observation of a correction, with the given identifier and time.
///
/// Each side is sorted, and the side whose first item sorts first is the first side, so a merge
/// and a split of the same two sides, in either order, share their subject.
pub(crate) fn observation(correction: Correction, id: String, at_ms: i64) -> Observation {
    let (mut first, mut second) = (correction.first, correction.second);
    if items(&second) < items(&first) {
        std::mem::swap(&mut first, &mut second);
    }
    let subject = identifiers(items(&first).into_iter().chain(items(&second)));
    let devices = |side: &Side| {
        let mut devices = side.devices.clone();
        devices.sort();
        devices.dedup();
        devices
    };
    let action = if correction.merge {
        Action::Merge
    } else {
        Action::Split
    };
    let payload = Payload {
        action: action.into(),
        first: only_identifiers(&first),
        second: only_identifiers(&second),
        first_devices: devices(&first),
        second_devices: devices(&second),
    };
    Observation {
        id: id.clone(),
        source: Some(Source {
            collector: String::new(),
            adapter: "rest".into(),
            run: id,
        }),
        observed_at_ms: at_ms,
        scope: correction.scope.into(),
        subject,
        kind: Some(Kind::of(kinds::CORRECTION.0, kinds::CORRECTION.1)),
        // A complete list of one: the repository keeps the later correction of its sides by the
        // order stored, so that a merge set again after its split is stored
        // (API-subject-data-ends-after-absence §29, §31). The reader in mod-inventory takes the
        // latest by
        // time observed, then by identifier.
        complete: true,
        payload: payload.encode_to_vec(),
    }
}

/// The identifiers a side names, sorted and each once, without its devices.
fn only_identifiers(side: &Side) -> Vec<Identifier> {
    let mut ids = side.identifiers.clone();
    ids.sort();
    ids.dedup();
    identifiers(ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn side(identifiers: &[(&str, &str)], devices: &[&str]) -> Side {
        Side {
            identifiers: identifiers
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
            devices: devices.iter().map(|d| (*d).to_owned()).collect(),
        }
    }

    fn correction(merge: bool, first: Side, second: Side) -> Observation {
        let sent = Correction {
            scope: core_model::Name::new("lab").unwrap(),
            merge,
            first,
            second,
        };
        observation(sent, "rest/1".into(), 0)
    }

    // Verifies: API-rest-on-axum-with-tokens
    #[test]
    fn a_merge_and_a_split_of_the_same_sides_in_either_order_share_their_subject() {
        let a = || side(&[("serial", "890:S"), ("address", "192.0.2.1")], &["lab/x"]);
        let b = || side(&[("address", "192.0.2.2")], &["lab/b", "lab/a"]);
        let merge = correction(true, a(), b());
        let split = correction(false, b(), a());
        assert_eq!(merge.subject, split.subject);
        let pairs: Vec<_> = merge
            .subject
            .iter()
            .map(|id| (id.kind.as_str(), id.value.as_str()))
            .collect();
        assert_eq!(
            pairs,
            [
                ("address", "192.0.2.1"),
                ("device", "lab/x"),
                ("serial", "890:S"),
                ("address", "192.0.2.2"),
                ("device", "lab/a"),
                ("device", "lab/b"),
            ]
        );
        let merged = Payload::decode(merge.payload.as_slice()).unwrap();
        let split = Payload::decode(split.payload.as_slice()).unwrap();
        assert_eq!(merged.action(), Action::Merge);
        assert_eq!(split.action(), Action::Split);
        assert_eq!(
            (&merged.first, &merged.second),
            (&split.first, &split.second)
        );
        assert_eq!(merged.first_devices, ["lab/x"]);
        assert_eq!(merged.second_devices, ["lab/a", "lab/b"]);
        assert_eq!(merge.kind, Some(Kind::of("inventory.correction", 1)));
        assert!(merge.complete);
    }
}
