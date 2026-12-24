//! Object identifiers in their dotted textual form, as a source writes them into a payload.

/// The prefix of an object identifier under which the enterprise number follows:
/// `iso.org.dod.internet.private.enterprise`.
pub const ENTERPRISES: &str = "1.3.6.1.4.1.";

/// The enterprise number of a dotted object identifier under the enterprises: the arc after
/// [`ENTERPRISES`], or `None` where the identifier names none.
///
/// - One leading dot, the textual form of tools such as Net-SNMP, is read as without it; several
///   leading dots name no number.
/// - The arc must be ASCII digits alone, so a sign names no number; leading zeros are read as the
///   number, so `0890` is 890.
/// - An arc beyond 2^32 − 1 names no number: each sub-identifier has a maximum value of 2^32 − 1
///   (RFC 2578, section 3.5, "OBJECT IDENTIFIER values", as read on 2026-12-24).
#[must_use]
pub fn enterprise(object_id: &str) -> Option<u32> {
    let dotted = object_id.strip_prefix('.').unwrap_or(object_id);
    let arc = dotted.strip_prefix(ENTERPRISES)?.split('.').next()?;
    if arc.is_empty() || !arc.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    arc.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Verifies: G-3 G-5
    #[test]
    fn the_enterprise_number_is_the_arc_after_the_enterprises_in_one_reading() {
        for (object_id, number) in [
            // The plain form, and the arc alone.
            ("1.3.6.1.4.1.890.1.15", Some(890)),
            ("1.3.6.1.4.1.890", Some(890)),
            // One leading dot, as Net-SNMP writes it.
            (".1.3.6.1.4.1.890.1", Some(890)),
            // Several leading dots.
            ("..1.3.6.1.4.1.890", None),
            // A sign.
            ("1.3.6.1.4.1.+890.1", None),
            ("1.3.6.1.4.1.-890.1", None),
            // Leading zeros.
            ("1.3.6.1.4.1.0890.1", Some(890)),
            // The largest sub-identifier, and one beyond it.
            ("1.3.6.1.4.1.4294967295.1", Some(u32::MAX)),
            ("1.3.6.1.4.1.4294967296.1", None),
            // An empty arc, an arc that is not digits, and identifiers outside the enterprises.
            ("1.3.6.1.4.1..1", None),
            ("1.3.6.1.4.1.", None),
            ("1.3.6.1.4.1.89x.1", None),
            ("1.3.6.1.2.1.890", None),
            ("1.3.6.1.4.1", None),
            ("", None),
        ] {
            assert_eq!(enterprise(object_id), number, "{object_id:?}");
        }
    }
}
