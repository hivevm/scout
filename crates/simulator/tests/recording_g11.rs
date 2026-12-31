//! The recordings of G-11 of the Zyxel GS1915-26HPv2, by SNMPv2c and by SNMPv3, which hold its
//! VLANs, bridge ports, and spanning tree: each is what `simulator record` writes and holds
//! nothing that looks like real data.

use simulator::recording::{anonymize, parse, render, suspicious};

/// Each recording by its file name, with its text and the number of observations it holds.
const RECORDINGS: [(&str, &str, usize); 2] = [
    (
        "zyxel-gs1915-26hpv2.g11.v2c.hex",
        include_str!("../recorded/zyxel-gs1915-26hpv2.g11.v2c.hex"),
        92,
    ),
    (
        "zyxel-gs1915-26hpv2.g11.v3.hex",
        include_str!("../recorded/zyxel-gs1915-26hpv2.g11.v3.hex"),
        91,
    ),
];

// Verifies: Q-6 G-11
/// Anonymizing the recording again and writing it with its origin gives the file as it stands, and
/// the check of real looking data finds nothing in it.
#[test]
fn the_recording_of_g11_is_what_record_writes_and_holds_nothing_that_looks_real() {
    for (file, text, count) in RECORDINGS {
        let (origin, observations) = parse(text).unwrap_or_else(|e| panic!("{file}: {e}"));
        assert!(
            origin.starts_with("Zyxel GS1915-26HPv2"),
            "{file}: {origin}"
        );
        assert_eq!(observations.len(), count, "{file}");
        assert_eq!(
            render(&origin, &anonymize(&observations).unwrap()),
            text,
            "{file}"
        );
        assert_eq!(suspicious(&observations), Vec::<String>::new(), "{file}");
    }
}
