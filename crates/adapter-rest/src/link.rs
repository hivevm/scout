//! A link set by hand as one `topology.correction/1` observation, whose subject is formed so that
//! the same two ends in either order share it (ARC-hand-set-links-are-corrections §2, §7).

use core_model::schema::topology::correction::v1::{
    Correction as Payload, End as Named, Port, correction::Action,
};
use core_model::{Identifier, Kind, Observation, Source, kinds};
use prost::Message;

use crate::json::{Holder, LinkByHand, LinkEnd};

/// An end as the items of its subject, as `topology.correction/1` states: `device` or
/// `placeholder` with its identifier, then `interface` with the index, or, where the index is 0,
/// `port` with the name.
pub(crate) fn items(end: &LinkEnd) -> [(String, String); 2] {
    let holder = match &end.holder {
        Holder::Device(id) => ("device".to_owned(), id.clone()),
        Holder::Placeholder(id) => ("placeholder".to_owned(), id.clone()),
    };
    let port = if end.interface == 0 {
        ("port".to_owned(), end.name.clone())
    } else {
        ("interface".to_owned(), end.interface.to_string())
    };
    [holder, port]
}

fn named(end: LinkEnd) -> Named {
    let (device, placeholder) = match end.holder {
        Holder::Device(id) => (id, String::new()),
        Holder::Placeholder(id) => (String::new(), id),
    };
    Named {
        device,
        placeholder,
        port: Some(Port {
            interface: end.interface,
            name: end.name,
        }),
    }
}

/// The observation of a link set by hand, with the given identifier and time. The end whose items
/// sort first is the first end.
pub(crate) fn observation(link: LinkByHand, id: String, at_ms: i64) -> Observation {
    let [mut first, mut second] = link.ends;
    if items(&second) < items(&first) {
        std::mem::swap(&mut first, &mut second);
    }
    let subject = items(&first)
        .into_iter()
        .chain(items(&second))
        .map(|(kind, value)| Identifier { kind, value })
        .collect();
    let payload = Payload {
        action: Action::Set.into(),
        first: Some(named(first)),
        second: Some(named(second)),
    };
    Observation {
        id: id.clone(),
        source: Some(Source {
            collector: String::new(),
            adapter: "rest".into(),
            run: id,
        }),
        observed_at_ms: at_ms,
        scope: link.scope.into(),
        subject,
        kind: Some(Kind::of(kinds::LINK_CORRECTION.0, kinds::LINK_CORRECTION.1)),
        // A complete list of one: the repository keeps the later correction of its two ends by
        // the order stored (API-subject-data-ends-after-absence §29, §31). The reader in
        // mod-topology takes
        // the latest by time observed, then by identifier.
        complete: true,
        payload: payload.encode_to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn end(holder: Holder, interface: u32, name: &str) -> LinkEnd {
        LinkEnd {
            holder,
            interface,
            name: name.into(),
        }
    }

    fn set(first: LinkEnd, second: LinkEnd) -> Observation {
        let link = LinkByHand {
            scope: core_model::Name::new("lab").unwrap(),
            ends: [first, second],
        };
        observation(link, "rest/1".into(), 0)
    }

    // Verifies: ARC-hand-set-links-are-corrections
    #[test]
    fn the_same_two_ends_in_either_order_give_the_same_subject() {
        let a = || end(Holder::Device("lab/a".into()), 3, "ge3");
        let p = || end(Holder::Placeholder("address:192.0.2.9".into()), 0, "Gi0/1");
        let one = set(p(), a());
        let other = set(a(), p());
        assert_eq!(one.subject, other.subject);
        let pairs: Vec<_> = one
            .subject
            .iter()
            .map(|id| (id.kind.as_str(), id.value.as_str()))
            .collect();
        assert_eq!(
            pairs,
            [
                ("device", "lab/a"),
                ("interface", "3"),
                ("placeholder", "address:192.0.2.9"),
                ("port", "Gi0/1"),
            ]
        );
        let payload = Payload::decode(one.payload.as_slice()).unwrap();
        assert_eq!(payload, Payload::decode(other.payload.as_slice()).unwrap());
        assert_eq!(payload.action(), Action::Set);
        assert_eq!(payload.first.unwrap().device, "lab/a");
        assert_eq!(payload.second.unwrap().placeholder, "address:192.0.2.9");
        assert_eq!(one.kind, Some(Kind::of("topology.correction", 1)));
        assert!(one.complete);
    }
}
