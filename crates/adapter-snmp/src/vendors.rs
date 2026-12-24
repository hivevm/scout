//! The vendors of network devices the adapter knows by the enterprise number in a device's
//! `sysObjectID`, and the model a vendor's devices name in their `sysDescr`.
//!
//! The numbers are those of the IANA registry of Private Enterprise Numbers,
//! <https://www.iana.org/assignments/enterprise-numbers.txt>, as read on 2026-12-24. Each name is
//! the short form of the organization the registry names: number 890 is "ZyXEL Communications
//! Corp." there and `Zyxel` here. A number not in the table names no vendor, and the inventory
//! keeps the number.

/// The prefix of an object identifier under which the enterprise number follows:
/// `iso.org.dod.internet.private.enterprise`.
const ENTERPRISES: &str = "1.3.6.1.4.1.";

/// The vendors in view, by their enterprise numbers in the order of the registry.
const VENDORS: [(u32, &str); 16] = [
    (9, "Cisco"),
    (11, "HP"),
    (171, "D-Link"),
    (872, "AVM"),
    (ZYXEL, "Zyxel"),
    (1916, "Extreme Networks"),
    (2011, "Huawei"),
    (2636, "Juniper"),
    (4526, "Netgear"),
    (11863, "TP-Link"),
    (12356, "Fortinet"),
    (14823, "Aruba"),
    (14988, "MikroTik"),
    (30065, "Arista"),
    (41112, "Ubiquiti"),
    (47196, "HPE"),
];

/// The enterprise number of Zyxel, the one vendor whose devices give their model alone as their
/// `sysDescr`. A Zyxel switch such as a GS1915 has no ENTITY-MIB, and its `sysDescr` is its model,
/// as seen on one (ticket 13 of `snmp-discovery`).
const ZYXEL: u32 = 890;

/// The enterprise number of a dotted object identifier under the enterprises.
fn enterprise(object_id: &str) -> Option<u32> {
    object_id
        .strip_prefix(ENTERPRISES)?
        .split('.')
        .next()?
        .parse()
        .ok()
}

/// The name of the vendor of a dotted object identifier; empty if the adapter knows none.
pub(crate) fn name(object_id: &str) -> String {
    let number = enterprise(object_id);
    VENDORS
        .iter()
        .find(|(n, _)| Some(*n) == number)
        .map_or("", |(_, name)| name)
        .to_owned()
}

/// The model a device names in its description: the description, where its vendor's devices give
/// their model there and it is one word; empty otherwise.
pub(crate) fn model(object_id: &str, description: &str) -> String {
    let word = description.trim();
    let one_word = !word.is_empty() && !word.contains(char::is_whitespace);
    if one_word && enterprise(object_id) == Some(ZYXEL) {
        word.to_owned()
    } else {
        String::new()
    }
}
