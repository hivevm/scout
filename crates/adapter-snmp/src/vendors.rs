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

/// What the adapter knows of a vendor.
struct Vendor {
    number: u32,
    name: &'static str,
    /// Whether its devices give their model alone as their `sysDescr`.
    model_in_description: bool,
}

const fn vendor(number: u32, name: &'static str) -> Vendor {
    Vendor {
        number,
        name,
        model_in_description: false,
    }
}

/// The vendors in view, by their enterprise numbers in the order of the registry.
const VENDORS: [Vendor; 16] = [
    vendor(9, "Cisco"),
    vendor(11, "HP"),
    vendor(171, "D-Link"),
    vendor(872, "AVM"),
    // A Zyxel switch such as a GS1915 has no ENTITY-MIB, and its `sysDescr` is its model, as seen on
    // one (ticket 13 of `snmp-discovery`).
    Vendor {
        number: 890,
        name: "Zyxel",
        model_in_description: true,
    },
    vendor(1916, "Extreme Networks"),
    vendor(2011, "Huawei"),
    vendor(2636, "Juniper"),
    vendor(4526, "Netgear"),
    vendor(11863, "TP-Link"),
    vendor(12356, "Fortinet"),
    vendor(14823, "Aruba"),
    vendor(14988, "MikroTik"),
    vendor(30065, "Arista"),
    vendor(41112, "Ubiquiti"),
    vendor(47196, "HPE"),
];

/// The vendor of a dotted object identifier under the enterprises, if the adapter knows it.
fn of(object_id: &str) -> Option<&'static Vendor> {
    let number: u32 = object_id
        .strip_prefix(ENTERPRISES)?
        .split('.')
        .next()?
        .parse()
        .ok()?;
    VENDORS.iter().find(|v| v.number == number)
}

/// The name of the vendor of a dotted object identifier; empty if the adapter knows none.
pub(crate) fn name(object_id: &str) -> String {
    of(object_id).map_or("", |v| v.name).to_owned()
}

/// The model a device names in its description: the description, where its vendor's devices give
/// their model there and it is one word; empty otherwise.
pub(crate) fn model(object_id: &str, description: &str) -> String {
    let word = description.trim();
    let one_word = !word.is_empty() && !word.contains(char::is_whitespace);
    if one_word && of(object_id).is_some_and(|v| v.model_in_description) {
        word.to_owned()
    } else {
        String::new()
    }
}
