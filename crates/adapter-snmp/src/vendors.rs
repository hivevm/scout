//! The vendors of network devices the adapter knows by the enterprise number in a device's
//! `sysObjectID`, and the model a vendor's devices name in their `sysDescr`.
//!
//! The numbers are those of the IANA registry of Private Enterprise Numbers,
//! <https://www.iana.org/assignments/enterprise-numbers.txt>, as read on 2026-12-24. Each name is
//! the short form of the organization the registry names: number 890 is "ZyXEL Communications
//! Corp." there and `Zyxel` here. A number not in the table names no vendor, and the inventory
//! keeps the number.

use core_model::object_id::enterprise;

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

#[cfg(test)]
mod tests {
    use super::*;

    // Verifies: G-3
    #[test]
    fn an_identifier_with_one_leading_dot_names_its_vendor_as_without_it() {
        assert_eq!(name(".1.3.6.1.4.1.890.1.15"), "Zyxel");
        assert_eq!(model(".1.3.6.1.4.1.890.1.15", "XS-24"), "XS-24");
        assert_eq!(name("..1.3.6.1.4.1.890.1.15"), "");
    }
}
