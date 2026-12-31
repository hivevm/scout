//! The recordings of the Zyxel GS1915-26HPv2, by SNMPv2c and by SNMPv3: each is what `simulator
//! record` writes, holds nothing that looks like real data, and keeps what the rules R1–R5 read.
//! The check of real looking data finds each shape it names, and anonymizing removes it.

use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::net::address::v1::Address;
use core_model::schema::topology::neighbor::v1::{Neighbor, Port};
use core_model::{Identifier, Kind, Observation, Source};
use prost::Message;
use simulator::recording::{RecordingError, anonymize, parse, render, suspicious};

/// Each recording by its file name, with its text and the number of observations it holds.
const RECORDINGS: [(&str, &str, usize); 2] = [
    (
        "zyxel-gs1915-26hpv2.v2c.hex",
        include_str!("../recorded/zyxel-gs1915-26hpv2.v2c.hex"),
        60,
    ),
    (
        "zyxel-gs1915-26hpv2.v3.hex",
        include_str!("../recorded/zyxel-gs1915-26hpv2.v3.hex"),
        60,
    ),
];

fn of_kind<M: Message + Default>(observations: &[Observation], kind: (&str, u32)) -> Vec<M> {
    observations
        .iter()
        .filter(|o| o.kind == Some(Kind::of(kind.0, kind.1)) && !o.payload.is_empty())
        .map(|o| M::decode(o.payload.as_slice()).unwrap())
        .collect()
}

// Verifies: Q-6
/// Anonymizing the recording again and writing it with its origin gives the file as it stands: the
/// file is what the command writes, and the made-up values are a fixed point of it.
#[test]
fn the_recording_is_what_record_writes() {
    for (file, text, _) in RECORDINGS {
        let (origin, observations) = parse(text).unwrap();
        assert!(
            origin.starts_with("Zyxel GS1915-26HPv2"),
            "{file}: {origin}"
        );
        assert_eq!(
            render(&origin, &anonymize(&observations).unwrap()),
            text,
            "{file}"
        );
    }
}

// Verifies: Q-6
#[test]
fn the_recording_holds_nothing_that_looks_like_real_data() {
    for (file, text, count) in RECORDINGS {
        let observations = parse(text).unwrap().1;
        assert_eq!(observations.len(), count, "{file}");
        assert_eq!(suspicious(&observations), Vec::<String>::new(), "{file}");
    }
}

// Verifies: Q-6
/// What R1–R5 read stays as the device answered it: the enterprise number and the model, no
/// ENTITY-MIB entry, the port at ifIndex 23 named by the number one below, the neighbour's port
/// given as a MAC with a description, and descriptions at ports without a neighbour.
#[test]
fn the_recording_keeps_what_the_rules_of_the_device_read() {
    for (file, text, _) in RECORDINGS {
        let (_, observations) = parse(text).unwrap_or_else(|e| panic!("{file}: {e}"));
        keeps_what_the_rules_of_the_device_read(file, observations);
    }
}

/// Asserts what R1–R5 read of the observations of `file`; each assertion names `file`.
fn keeps_what_the_rules_of_the_device_read(file: &str, observations: Vec<Observation>) {
    use core_model::kinds;
    let [system] = of_kind::<System>(&observations, kinds::SYSTEM)
        .try_into()
        .unwrap_or_else(|systems| panic!("{file}: one system: {systems:?}"));
    assert_eq!(system.object_id, "1.3.6.1.4.1.890.1.15", "{file}");
    assert_eq!(system.description, "GS1915-26HPv2", "{file}");
    let components: Vec<_> = observations
        .iter()
        .filter(|o| o.kind == Some(Kind::of(kinds::COMPONENT.0, kinds::COMPONENT.1)))
        .collect();
    assert_eq!(components.len(), 1, "{file}");
    assert!(
        components[0].payload.is_empty(),
        "{file}: the empty list alone"
    );
    let interfaces = of_kind::<Interface>(&observations, kinds::INTERFACE);
    let at = |index: u32| {
        interfaces
            .iter()
            .find(|i| i.index == index)
            .unwrap_or_else(|| panic!("{file}: no interface at ifIndex {index}"))
    };
    assert_eq!(
        (at(23).name.as_str(), at(23).description.as_str()),
        ("eth22", "Uplink"),
        "{file}"
    );
    assert_eq!(at(1).description, "Port 1", "{file}");
    let [lldp, cdp] = of_kind::<Neighbor>(&observations, kinds::NEIGHBOR)
        .try_into()
        .unwrap_or_else(|neighbors| panic!("{file}: two neighbours: {neighbors:?}"));
    assert_eq!(cdp.protocol, "cdp", "{file}");
    let local = lldp
        .local_port
        .unwrap_or_else(|| panic!("{file}: no local port"));
    assert_eq!((local.id.as_str(), local.number), ("23", 23), "{file}");
    let port = lldp.port.unwrap_or_else(|| panic!("{file}: no port"));
    assert_eq!(port.id_type, kinds::port_id::MAC, "{file}");
    assert_eq!(port.id, lldp.chassis_id, "{file}");
    assert_eq!(port.description, "LAN:3", "{file}");
}

/// A query of a device with real-looking values: a MAC of a vendor's range, private addresses, and
/// names of its own. None of them is of a real device.
fn real_looking() -> Vec<Observation> {
    let observation = |n: usize, kind: (&str, u32), payload: Vec<u8>| Observation {
        id: format!("scout/run-1/10.20.30.40/{n}"),
        source: Some(Source {
            collector: "scout".into(),
            adapter: "snmp".into(),
            run: "run-1".into(),
        }),
        observed_at_ms: 1_000,
        scope: "office".into(),
        subject: vec![
            Identifier::of("address", "10.20.30.40"),
            Identifier::of("engine-id", "8000037a03001349abcdef"),
        ],
        kind: Some(Kind::of(kind.0, kind.1)),
        complete: true,
        payload,
    };
    let uplink = Interface {
        index: 2,
        name: "port1".into(),
        r#type: 6,
        mac: "00-13-49-AB-CD-EF".into(),
        description: "to the core".into(),
        ..Interface::default()
    };
    let camera = Interface {
        index: 3,
        name: "port2".into(),
        description: "hall".into(),
        ..uplink.clone()
    };
    let neighbour = Neighbor {
        management_addresses: vec!["10.20.30.1".into(), "fd12:3456::1".into()],
        protocol: "lldp".into(),
        local_port: Some(Port {
            id: "2".into(),
            id_type: "local".into(),
            description: "to the core".into(),
            number: 2,
        }),
        chassis_id: "001349000042".into(),
        port: Some(Port {
            id: "00:13:49:00:00:42".into(),
            id_type: "mac".into(),
            description: "ge7".into(),
            number: 0,
        }),
        name: "core.office".into(),
    };
    vec![
        observation(
            0,
            ("inventory.system", 1),
            System {
                name: "access-3".into(),
                object_id: "1.3.6.1.4.1.890.1.15".into(),
                ..System::default()
            }
            .encode_to_vec(),
        ),
        observation(1, ("inventory.interface", 1), camera.encode_to_vec()),
        observation(2, ("inventory.interface", 1), uplink.encode_to_vec()),
        observation(
            3,
            ("net.address", 1),
            Address {
                address: "fd12:3456::40".into(),
                ..Address::default()
            }
            .encode_to_vec(),
        ),
        observation(4, ("topology.neighbor", 1), neighbour.encode_to_vec()),
    ]
}

// Verifies: Q-6
/// The check finds each shape of real-looking data it names, so that its silence on the recording
/// says something; anonymizing leaves none, and makes each value up the same way throughout.
#[test]
fn the_check_finds_real_looking_data_and_anonymizing_leaves_none() {
    let real = real_looking();
    let found = suspicious(&real).join("\n");
    for shape in [
        "the IPv4 address 10.20.30.40",
        "the IPv4 address 10.20.30.1",
        "the IPv6 address fd12:3456::1",
        "the IPv6 address fd12:3456::40",
        "the MAC 00-13-49-AB-CD-EF",
        "the MAC 00:13:49:00:00:42",
        "hex digits 8000037a03001349abcdef",
        "the scope \"office\"",
        "the system name \"access-3\"",
        "the port name \"port1\"",
        "the description \"hall\"",
        "the neighbour's name \"core.office\"",
        "the local port's description \"to the core\"",
    ] {
        assert!(found.contains(shape), "{shape} is not found in:\n{found}");
    }
    let anonymous = anonymize(&real).unwrap();
    assert_eq!(suspicious(&anonymous), Vec::<String>::new());
    let interfaces = of_kind::<Interface>(&anonymous, core_model::kinds::INTERFACE);
    let shown: Vec<_> = interfaces
        .iter()
        .map(|i| {
            (
                i.index,
                i.name.as_str(),
                i.mac.as_str(),
                i.description.as_str(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            (3, "eth2", "02:00:00:00:00:01", "Port 1"),
            (2, "eth1", "02:00:00:00:00:01", "Uplink"),
        ]
    );
    let [neighbour] = of_kind::<Neighbor>(&anonymous, core_model::kinds::NEIGHBOR)
        .try_into()
        .unwrap();
    assert_eq!(neighbour.management_addresses, ["192.0.2.2", "2001:db8::2"]);
    assert_eq!(neighbour.chassis_id, "02:00:00:00:00:02");
    assert_eq!(neighbour.port.unwrap().id, "02:00:00:00:00:02");
    assert_eq!(neighbour.local_port.unwrap().description, "Uplink");
    assert_eq!(neighbour.name, "neighbour-1");
    assert_eq!(
        anonymous[0].subject,
        [
            Identifier::of("address", "192.0.2.1"),
            Identifier::of("engine-id", "8000037a03020000000001"),
        ]
    );
    assert_eq!(anonymous[0].id, "scout/run-1/192.0.2.1/0");
}

// Verifies: Q-6
/// What it cannot make up it refuses, rather than pass it on unread.
#[test]
fn anonymizing_refuses_what_it_does_not_know() {
    let mut unknown = real_looking().remove(0);
    unknown.kind = Some(Kind::of("inventory.rack", 1));
    let refused = |o: Observation| anonymize(&[o]).unwrap_err();
    assert_eq!(
        refused(unknown.clone()),
        RecordingError("a kind not anonymized: inventory.rack/1".into())
    );
    // The message is what `simulator record` prints when it refuses.
    assert_eq!(
        refused(unknown.clone()).to_string(),
        "a kind not anonymized: inventory.rack/1"
    );
    unknown.payload = Vec::new();
    assert_eq!(
        refused(unknown.clone()),
        RecordingError("a kind not anonymized: inventory.rack/1".into())
    );
    let mut text_engine = real_looking().remove(0);
    text_engine.subject[1] = Identifier::of("engine-id", "80001f8804736f6d65");
    assert!(
        refused(text_engine)
            .0
            .starts_with("an engine ID of a format")
    );
    let mut identifier = real_looking().remove(0);
    identifier
        .subject
        .push(Identifier::of("location", "basement"));
    assert_eq!(
        refused(identifier),
        RecordingError("an identifier not anonymized: location".into())
    );
    let mut hex_segment = real_looking().remove(0);
    hex_segment.id = "scout/run-1/0013a1b2c3d4/0".into();
    assert_eq!(
        refused(hex_segment),
        RecordingError("a segment of an ID that reads as a MAC: \"0013a1b2c3d4\"".into())
    );
}

// Verifies: Q-6
/// A failure's reason and step, a neighbour's port ID, and the name of an interface without a MAC
/// are free text it cannot make up, so it refuses them unless they are of a shape it knows.
#[test]
fn anonymizing_refuses_free_text() {
    use core_model::kinds;
    use core_model::schema::collect::failure::v1::Failure;
    let refused = |o: Observation| anonymize(&[o]).unwrap_err().0;
    let with = |kind: (&str, u32), payload: Vec<u8>| {
        let mut observation = real_looking().remove(0);
        observation.kind = Some(Kind::of(kind.0, kind.1));
        observation.payload = payload;
        observation
    };
    let failure = |step: &str, reason: &str| Failure {
        target: "10.20.30.40".into(),
        step: step.into(),
        reason: reason.into(),
        answered: true,
    };
    assert_eq!(
        refused(with(
            kinds::FAILURE,
            failure("interfaces", "timeout of user ops").encode_to_vec()
        )),
        "a failure with its reason, at step \"interfaces\""
    );
    assert_eq!(
        refused(with(kinds::FAILURE, failure("racks", "").encode_to_vec())),
        "a failure of a step not known: \"racks\""
    );
    let neighbour = Neighbor {
        port: Some(Port {
            id: "to core".into(),
            id_type: kinds::port_id::INTERFACE_ALIAS.into(),
            ..Port::default()
        }),
        ..Neighbor::default()
    };
    assert_eq!(
        refused(with(kinds::NEIGHBOR, neighbour.encode_to_vec())),
        "a neighbour's port not anonymized: interface-alias"
    );
    let vlan = Interface {
        name: "office vlan".into(),
        ..Interface::default()
    };
    assert!(
        refused(with(kinds::INTERFACE, vlan.encode_to_vec()))
            .starts_with("an interface without a MAC not named by letters and digits")
    );
}

// Verifies: Q-6
/// A MAC is read with its twelve digits together or apart by a separator between each pair, and
/// refused when it has another number of digits or of separators.
#[test]
fn anonymizing_reads_a_mac_by_its_shape() {
    let at = |mac: &str| {
        let mut observation = real_looking().remove(2);
        observation.payload = Interface {
            name: "port1".into(),
            mac: mac.into(),
            ..Interface::default()
        }
        .encode_to_vec();
        anonymize(&[observation]).map(|made| {
            of_kind::<Interface>(&made, ("inventory.interface", 1))
                .remove(0)
                .mac
        })
    };
    for mac in ["02000000000a", "02-00-00-00-00-0B", "02:00:00:00:00:0c"] {
        // The MAC of the subject's engine ID is the first made up.
        assert_eq!(at(mac), Ok("02:00:00:00:00:02".into()), "{mac}");
    }
    for mac in ["0200:0000:000d", "02:00:00:00:0e"] {
        assert_eq!(
            at(mac),
            Err(RecordingError(format!("not a MAC: {mac:?}"))),
            "{mac}"
        );
    }
}

// Verifies: Q-6
/// The text it keeps is checked against the shape the doc of `suspicious` states for it, so that
/// text of another shape is found rather than kept unread.
#[test]
fn the_check_finds_kept_text_of_another_shape() {
    use core_model::kinds;
    use core_model::schema::inventory::component::v1::Component;
    let mut observation = real_looking().remove(0);
    observation.id = "scout/run-1/10.20.30.40/basement rack/0".into();
    observation.source = Some(Source {
        collector: "scout at the office".into(),
        adapter: "snmp".into(),
        run: "run-1".into(),
    });
    observation.payload = System {
        name: "switch-1".into(),
        description: "Access switch, 2nd floor".into(),
        object_id: "1.3.6.1.4.1.890.1.15".into(),
        ..System::default()
    }
    .encode_to_vec();
    let mut component = observation.clone();
    component.kind = Some(Kind::of(kinds::COMPONENT.0, kinds::COMPONENT.1));
    component.payload = Component {
        name: "Room 4 PSU".into(),
        ..Component::default()
    }
    .encode_to_vec();
    let mut neighbour = observation.clone();
    neighbour.kind = Some(Kind::of(kinds::NEIGHBOR.0, kinds::NEIGHBOR.1));
    neighbour.payload = Neighbor {
        port: Some(Port {
            id: "7".into(),
            id_type: kinds::port_id::LOCAL.into(),
            description: "to the printer".into(),
            number: 7,
        }),
        ..Neighbor::default()
    }
    .encode_to_vec();
    let found = suspicious(&[observation, component, neighbour]).join("\n");
    for shape in [
        "the segment of the ID \"basement rack\"",
        "the collector \"scout at the office\"",
        "the system description \"Access switch, 2nd floor\"",
        "the component's name \"Room 4 PSU\"",
        "the neighbour's port description \"to the printer\"",
    ] {
        assert!(found.contains(shape), "{shape} is not found in:\n{found}");
    }
}

// Verifies: Q-6
/// A MAC written with spaces or dots, and twelve hex digits without a letter, are found too.
#[test]
fn the_check_finds_a_mac_however_written() {
    let mut observations = Vec::new();
    for (n, description) in [
        "by 00 13 49 ab cd ef",
        "by 0013.49ab.cdef",
        "by 001349123456",
        "by 00020000aabb",
    ]
    .into_iter()
    .enumerate()
    {
        let mut observation = real_looking().remove(1);
        observation.id = format!("scout/run-1/192.0.2.1/{n}");
        observation.payload = Interface {
            description: description.into(),
            ..Interface::default()
        }
        .encode_to_vec();
        observations.push(observation);
    }
    let found = suspicious(&observations).join("\n");
    for shape in [
        "the MAC 00 13 49 ab cd ef",
        "the MAC 0013.49ab.cdef",
        "hex digits 001349123456",
        "hex digits 00020000aabb",
    ] {
        assert!(found.contains(shape), "{shape} is not found in:\n{found}");
    }
}

// Verifies: Q-6
/// A payload of a kind the check knows that does not decode is a finding, not a pass, and
/// anonymizing refuses it. Both name the kind with its version.
#[test]
fn the_check_finds_a_payload_that_does_not_decode() {
    let mut observation = real_looking().remove(1);
    observation.payload = vec![0xff, 0xff, 0xff];
    let found = suspicious(std::slice::from_ref(&observation)).join("\n");
    assert!(
        found.contains("the payload \"inventory.interface/1\""),
        "{found}"
    );
    let refused = anonymize(&[observation]).unwrap_err().0;
    assert!(
        refused.starts_with("a inventory.interface/1 that does not decode: "),
        "{refused}"
    );
}

/// An observation of `real_looking` of the kind given, with the payload given.
fn with(kind: (&str, u32), payload: Vec<u8>) -> Observation {
    let mut observation = real_looking().remove(0);
    observation.kind = Some(Kind::of(kind.0, kind.1));
    observation.payload = payload;
    observation
}

// Verifies: Q-6
/// Each kind it makes up is read by its name and its version: a later version of it, whose
/// payload it cannot know, is refused as a kind it does not know, named with its version, shown
/// as its bytes, and found by the check.
#[test]
fn anonymizing_refuses_a_version_it_does_not_know() {
    use core_model::kinds;
    use core_model::schema::collect::failure::v1::Failure;
    use core_model::schema::discovery::reachable::v1::Reachable;
    use core_model::schema::inventory::component::v1::Component;
    let payloads = [
        (
            kinds::REACHABLE,
            Reachable {
                address: "10.20.30.40".into(),
            }
            .encode_to_vec(),
        ),
        (
            kinds::SYSTEM,
            System {
                name: "access-3".into(),
                ..System::default()
            }
            .encode_to_vec(),
        ),
        (
            kinds::COMPONENT,
            Component {
                serial_number: "S1234".into(),
                ..Component::default()
            }
            .encode_to_vec(),
        ),
        (kinds::INTERFACE, real_looking().remove(1).payload),
        (kinds::NET_ADDRESS, real_looking().remove(3).payload),
        (kinds::NEIGHBOR, real_looking().remove(4).payload),
        (
            kinds::FAILURE,
            Failure {
                target: "10.20.30.40".into(),
                step: "target".into(),
                ..Failure::default()
            }
            .encode_to_vec(),
        ),
    ];
    for ((name, version), payload) in payloads {
        assert!(
            anonymize(&[with((name, version), payload.clone())]).is_ok(),
            "{name}/{version}"
        );
        let later = [with((name, version + 1), payload.clone())];
        let kind = format!("{name}/{}", version + 1);
        assert_eq!(
            anonymize(&later),
            Err(RecordingError(format!("a kind not anonymized: {kind}")))
        );
        // An entry that is gone, with an empty payload, is refused all the same.
        assert_eq!(
            anonymize(&[with((name, version + 1), Vec::new())]),
            Err(RecordingError(format!("a kind not anonymized: {kind}")))
        );
        let found = suspicious(&later).join("\n");
        assert!(found.contains(&format!("the kind {kind:?}")), "{found}");
        let rendered = render("test", &later);
        assert!(
            rendered.contains(&format!("\n# {payload:?}\n")),
            "{rendered}"
        );
    }
}

// Verifies: Q-6
/// An engine ID is made up only in the MAC format: the high bit of the enterprise set, the format
/// 3, and six bytes. One without the high bit, or with another number of bytes, is refused rather
/// than have bytes of it taken for a MAC.
#[test]
fn anonymizing_makes_up_an_engine_id_only_of_the_mac_format() {
    let at = |engine_id: &str| {
        let mut observation = real_looking().remove(0);
        observation.subject[1] = Identifier::of("engine-id", engine_id);
        anonymize(&[observation]).map(|made| made[0].subject[1].value.clone())
    };
    assert_eq!(
        at("8000037a03001349abcdef"),
        Ok("8000037a03020000000001".into())
    );
    for engine_id in [
        "0000037a03001349abcdef",
        "8000037a03001349abcd",
        "8000037a03001349abcdef01",
    ] {
        assert_eq!(
            at(engine_id),
            Err(RecordingError(format!(
                "an engine ID of a format not anonymized: {engine_id:?}"
            ))),
            "{engine_id}"
        );
    }
}

// Verifies: Q-6
/// A port given by its network address has the address made up, as every other address.
#[test]
fn anonymizing_makes_up_the_address_of_a_port() {
    use core_model::kinds;
    let neighbour = Neighbor {
        port: Some(Port {
            id: "10.20.30.50".into(),
            id_type: kinds::port_id::NETWORK_ADDRESS.into(),
            ..Port::default()
        }),
        ..Neighbor::default()
    };
    let made = anonymize(&[with(kinds::NEIGHBOR, neighbour.encode_to_vec())]).unwrap();
    let [neighbour] = of_kind::<Neighbor>(&made, kinds::NEIGHBOR)
        .try_into()
        .unwrap();
    // The subject's address is the first made up.
    assert_eq!(neighbour.port.unwrap().id, "192.0.2.2");
}

// Verifies: Q-6
/// A component's serial number is made up, and the check reads the text of a component decoded,
/// so that a MAC in it is found.
#[test]
fn a_component_is_anonymized_and_read_decoded() {
    use core_model::kinds;
    use core_model::schema::inventory::component::v1::Component;
    let component = |serial_number: &str, firmware: &str| {
        with(
            kinds::COMPONENT,
            Component {
                name: "PSU".into(),
                serial_number: serial_number.into(),
                firmware: firmware.into(),
                ..Component::default()
            }
            .encode_to_vec(),
        )
    };
    let made = anonymize(&[component("SN-X1", "V4.80")]).unwrap();
    let [made_component] = of_kind::<Component>(&made, kinds::COMPONENT)
        .try_into()
        .unwrap();
    assert_eq!(made_component.serial_number, "SERIAL-1");
    assert_eq!(suspicious(&made), Vec::<String>::new());
    let found = suspicious(&[component("SERIAL-1", "00-13-49-AB-CD-EF")]).join("\n");
    assert!(found.contains("the MAC 00-13-49-AB-CD-EF"), "{found}");
}

// Verifies: Q-6
/// The payload of a kind the recording does not know is shown as its bytes, not read as a message
/// of another kind.
#[test]
fn a_payload_of_a_kind_not_known_is_shown_as_its_bytes() {
    let rendered = render("test", &[with(("inventory.rack", 1), vec![8, 1])]);
    assert!(rendered.contains("\n# [8, 1]\n"), "{rendered}");
}

// Verifies: Q-6
/// An interface with a MAC is renamed by the number its name ends in, so one whose name does not
/// end in a number is refused rather than renamed by a part of its name.
#[test]
fn anonymizing_refuses_a_port_name_without_its_number() {
    use core_model::kinds;
    for name in ["uplink", "ge1a"] {
        let interface = Interface {
            name: name.into(),
            mac: "00:13:49:ab:cd:ef".into(),
            ..Interface::default()
        };
        assert_eq!(
            anonymize(&[with(kinds::INTERFACE, interface.encode_to_vec())]),
            Err(RecordingError(format!(
                "a port name without its number: {name:?}"
            ))),
            "{name}"
        );
    }
}

// Verifies: Q-6
/// An interface without a MAC is named by letters and then digits, so a name of digits alone is
/// refused.
#[test]
fn anonymizing_refuses_an_interface_named_by_digits_alone() {
    let interface = Interface {
        name: "42".into(),
        ..Interface::default()
    };
    assert!(
        anonymize(&[with(
            core_model::kinds::INTERFACE,
            interface.encode_to_vec()
        )])
        .unwrap_err()
        .0
        .starts_with("an interface without a MAC not named by letters and digits")
    );
}

// Verifies: Q-6
/// The made-up IPv4 addresses are 192.0.2.1 to 192.0.2.254; one more is refused, not made the
/// broadcast address.
#[test]
fn anonymizing_refuses_more_ipv4_addresses_than_it_makes_up() {
    let neighbour = |count: u8| {
        let addresses = (1..=count).map(|n| format!("10.0.1.{n}")).collect();
        let neighbour = Neighbor {
            management_addresses: addresses,
            ..Neighbor::default()
        };
        with(core_model::kinds::NEIGHBOR, neighbour.encode_to_vec())
    };
    // The subject's address is one more.
    let made = anonymize(&[neighbour(253)]).unwrap();
    let [made] = of_kind::<Neighbor>(&made, core_model::kinds::NEIGHBOR)
        .try_into()
        .unwrap();
    assert_eq!(made.management_addresses.last().unwrap(), "192.0.2.254");
    assert_eq!(
        anonymize(&[neighbour(254)]),
        Err(RecordingError(
            "more IPv4 addresses than 192.0.2.0/24 holds".into()
        ))
    );
}

// Verifies: Q-6
/// Text just off the shape the check states for it is found: a port named `eth` without its
/// number, a run with a word, a system named by the number 0, and a neighbour's port description
/// of a number alone.
#[test]
fn the_check_finds_text_just_off_its_shape() {
    use core_model::kinds;
    let mut port = with(
        kinds::INTERFACE,
        Interface {
            name: "eth".into(),
            mac: "02:00:00:00:00:01".into(),
            ..Interface::default()
        }
        .encode_to_vec(),
    );
    port.source = Some(Source {
        collector: "scout".into(),
        adapter: "snmp".into(),
        run: "run-office".into(),
    });
    let system = with(
        kinds::SYSTEM,
        System {
            name: "switch-0".into(),
            ..System::default()
        }
        .encode_to_vec(),
    );
    let neighbour = with(
        kinds::NEIGHBOR,
        Neighbor {
            port: Some(Port {
                id: "7".into(),
                id_type: kinds::port_id::LOCAL.into(),
                description: "7".into(),
                number: 7,
            }),
            ..Neighbor::default()
        }
        .encode_to_vec(),
    );
    let found = suspicious(&[port, system, neighbour]).join("\n");
    for shape in [
        "the port name \"eth\"",
        "the run \"run-office\"",
        "the system name \"switch-0\"",
        "the neighbour's port description \"7\"",
    ] {
        assert!(found.contains(shape), "{shape} is not found in:\n{found}");
    }
}

/// The real-looking MAC address of the recorded switch's interfaces, and of an endpoint it
/// learned, of RFC 7042 for documentation; and the switch's own address, its resolved address,
/// and the endpoint's, of RFC 5737's `198.51.100.0/24`, which the anonymizer reads as real.
const SWITCH_MAC: &str = "00:00:5e:00:53:10";
const ENDPOINT_MAC: &str = "00:00:5e:00:53:01";
const SWITCH: &str = "198.51.100.10";
const SWITCH_RESOLVED: &str = "198.51.100.20";
const ENDPOINT: &str = "198.51.100.30";
/// A multicast MAC address of RFC 7042 for documentation, which names no device.
const MULTICAST_MAC: &str = "01:00:5e:90:10:01";
/// A virtual MAC address of a VRRP router group, which names no device.
const VRRP_MAC: &str = "00:00:5e:00:01:07";

/// What a database stores of one switch's query: it answered; its ports 1 and 5, named `eth<n>`
/// as the anonymizer names them so that the name stays, hold its MAC address; its forwarding table
/// holds that MAC address as its own and the endpoint's as learned at port 5; and its resolution
/// table resolves an address to each.
fn entries() -> Vec<Observation> {
    use core_model::kinds;
    use core_model::schema::discovery::reachable::v1::Reachable;
    use core_model::schema::net::resolution::v1::Resolution;
    use core_model::schema::topology::forwarding::v1::Forwarding;
    let interface = |index: u32| Interface {
        index,
        name: format!("eth{index}"),
        r#type: 6,
        mac: SWITCH_MAC.into(),
        ..Interface::default()
    };
    let forwarding = |mac: &str, port: u32, status: &str| Forwarding {
        mac: mac.into(),
        interface_index: port,
        bridge_port: port,
        vlan: 1,
        status: status.into(),
    };
    let resolution = |address: &str, mac: &str, kind: &str| Resolution {
        address: address.into(),
        mac: mac.into(),
        interface_index: 1,
        r#type: kind.into(),
    };
    let payloads = [
        (
            kinds::REACHABLE,
            Reachable {
                address: SWITCH.into(),
            }
            .encode_to_vec(),
        ),
        (kinds::INTERFACE, interface(1).encode_to_vec()),
        (kinds::INTERFACE, interface(5).encode_to_vec()),
        (
            kinds::FORWARDING,
            forwarding(SWITCH_MAC, 0, "self").encode_to_vec(),
        ),
        (
            kinds::FORWARDING,
            forwarding(ENDPOINT_MAC, 5, "learned").encode_to_vec(),
        ),
        (
            kinds::RESOLUTION,
            resolution(SWITCH_RESOLVED, SWITCH_MAC, "local").encode_to_vec(),
        ),
        (
            kinds::RESOLUTION,
            resolution(ENDPOINT, ENDPOINT_MAC, "dynamic").encode_to_vec(),
        ),
    ];
    payloads
        .into_iter()
        .enumerate()
        .map(|(n, (kind, payload))| Observation {
            id: format!("scout/run-1/{SWITCH}/{n}"),
            source: Some(Source {
                collector: "scout".into(),
                adapter: "snmp".into(),
                run: "run-1".into(),
            }),
            observed_at_ms: 1_000,
            scope: "office".into(),
            subject: vec![Identifier::of("address", SWITCH)],
            kind: Some(Kind::of(kind.0, kind.1)),
            complete: true,
            payload,
        })
        .collect()
}

// Verifies: Q-6
/// The forwarding entry of the switch's own MAC address, its interfaces, and the resolution entry
/// of it hold the same made-up MAC address; each resolution entry holds a made-up address of RFC
/// 5737; the port, the interface index, the VLAN, the status, and the type stay.
#[test]
fn a_recording_makes_up_the_addresses_of_forwarding_and_resolution_entries() {
    use core_model::kinds;
    use core_model::schema::net::resolution::v1::Resolution;
    use core_model::schema::topology::forwarding::v1::Forwarding;
    let made = anonymize(&entries()).unwrap();
    assert_eq!(suspicious(&made), Vec::<String>::new());
    let macs: Vec<_> = of_kind::<Interface>(&made, kinds::INTERFACE)
        .into_iter()
        .map(|i| i.mac)
        .collect();
    assert_eq!(macs, ["02:00:00:00:00:01", "02:00:00:00:00:01"]);
    let forwarding: Vec<_> = of_kind::<Forwarding>(&made, kinds::FORWARDING)
        .into_iter()
        .map(|f| (f.mac, f.interface_index, f.bridge_port, f.vlan, f.status))
        .collect();
    assert_eq!(
        forwarding,
        [
            ("02:00:00:00:00:01".into(), 0, 0, 1, "self".into()),
            ("02:00:00:00:00:02".into(), 5, 5, 1, "learned".into()),
        ]
    );
    let resolution: Vec<_> = of_kind::<Resolution>(&made, kinds::RESOLUTION)
        .into_iter()
        .map(|r| (r.address, r.mac, r.interface_index, r.r#type))
        .collect();
    // The switch's own address is the first made up.
    assert_eq!(
        resolution,
        [
            (
                "192.0.2.2".into(),
                "02:00:00:00:00:01".into(),
                1,
                "local".into()
            ),
            (
                "192.0.2.3".into(),
                "02:00:00:00:00:02".into(),
                1,
                "dynamic".into()
            ),
        ]
    );
    // An entry that is gone, with an empty payload, and an entry of neither MAC nor address, as a
    // device gives where its own is not of six bytes or of an IP address, stay so.
    let mut empty = entries();
    empty.truncate(1);
    for (kind, payload) in [
        (kinds::FORWARDING, Vec::new()),
        (kinds::RESOLUTION, Vec::new()),
        (kinds::FORWARDING, Forwarding::default().encode_to_vec()),
        (kinds::RESOLUTION, Resolution::default().encode_to_vec()),
    ] {
        empty.push(with(kind, payload));
    }
    let made = anonymize(&empty).unwrap();
    for (made, real) in made.iter().zip(&empty).skip(1) {
        assert_eq!(made.payload, real.payload, "{made:?}");
    }
    // A MAC address that names no device is made up as one that names none either, numbered apart
    // from the others, the same value by the same made-up one; a router group's virtual one as a
    // VRRP one, numbered apart from the rest.
    let mut groups = entries();
    for mac in [MULTICAST_MAC, VRRP_MAC, MULTICAST_MAC, "00:00:00:00:00:00"] {
        let entry = Forwarding {
            mac: mac.into(),
            interface_index: 5,
            bridge_port: 5,
            vlan: 1,
            status: "learned".into(),
        };
        groups.push(with(kinds::FORWARDING, entry.encode_to_vec()));
    }
    let made = anonymize(&groups).unwrap();
    assert_eq!(suspicious(&made), Vec::<String>::new());
    let macs: Vec<_> = of_kind::<Forwarding>(&made, kinds::FORWARDING)
        .into_iter()
        .map(|f| f.mac)
        .collect();
    assert_eq!(
        macs,
        [
            "02:00:00:00:00:01",
            "02:00:00:00:00:02",
            "03:00:00:00:00:01",
            "00:00:5e:00:01:01",
            "03:00:00:00:00:01",
            "03:00:00:00:00:02",
        ]
    );
}

// Verifies: Q-6
/// A failure of reading the forwarding or the resolution table is refused by its reason, as one of
/// every other step, and kept without one.
#[test]
fn a_failure_of_reading_the_entries_is_refused_by_its_reason() {
    use core_model::kinds;
    use core_model::schema::collect::failure::v1::Failure;
    for step in ["forwarding", "resolution"] {
        let failure = |reason: &str| {
            let failure = Failure {
                target: SWITCH.into(),
                step: step.into(),
                reason: reason.into(),
                answered: true,
            };
            with(kinds::FAILURE, failure.encode_to_vec())
        };
        assert_eq!(
            anonymize(&[failure("cut at row 4")]).unwrap_err().0,
            format!("a failure with its reason, at step {step:?}")
        );
        let made = anonymize(&[failure("")]).unwrap();
        assert_eq!(suspicious(&made), Vec::<String>::new());
    }
}

// Verifies: Q-6
/// An entry that still holds a MAC address or an address the anonymizer did not make up, or a
/// status or a type of another shape than a word, is found.
#[test]
fn a_recording_that_still_holds_a_real_mac_address_is_refused() {
    use core_model::kinds;
    use core_model::schema::net::resolution::v1::Resolution;
    use core_model::schema::topology::forwarding::v1::Forwarding;
    let made = anonymize(&entries()).unwrap();
    let mut forwarding = made[4].clone();
    let mut entry = Forwarding::decode(forwarding.payload.as_slice()).unwrap();
    entry.mac = ENDPOINT_MAC.into();
    forwarding.payload = entry.encode_to_vec();
    let mut resolution = made[6].clone();
    let mut entry = Resolution::decode(resolution.payload.as_slice()).unwrap();
    entry.address = ENDPOINT.into();
    entry.mac = "00:00:5e:00:53:02".into();
    resolution.payload = entry.encode_to_vec();
    let status = with(
        kinds::FORWARDING,
        Forwarding {
            status: "learned at desk 4".into(),
            ..Forwarding::default()
        }
        .encode_to_vec(),
    );
    let kind = with(
        kinds::RESOLUTION,
        Resolution {
            r#type: "Static".into(),
            ..Resolution::default()
        }
        .encode_to_vec(),
    );
    let group = |mac: &str| {
        let mut group = made[4].clone();
        let mut entry = Forwarding::decode(group.payload.as_slice()).unwrap();
        entry.mac = mac.into();
        group.payload = entry.encode_to_vec();
        group
    };
    // A made-up MAC address that names no device is admitted, a real one is not; but a real VRRP
    // one is of the form of a made-up one, and is admitted as well.
    assert_eq!(
        suspicious(&[group("03:00:00:00:00:01"), group(VRRP_MAC)]),
        Vec::<String>::new()
    );
    let multicast = group(MULTICAST_MAC);
    let found = suspicious(&[forwarding, resolution, status, kind, multicast]).join("\n");
    for shape in [
        "the MAC 00:00:5e:00:53:01",
        "the MAC 00:00:5e:00:53:02",
        "the MAC 01:00:5e:90:10:01",
        "the IPv4 address 198.51.100.30",
        "the forwarding status \"learned at desk 4\"",
        "the resolution type \"Static\"",
    ] {
        assert!(found.contains(shape), "{shape} is not found in:\n{found}");
    }
}

/// What a database stores of a switch that names a router group's virtual MAC, link-local, and
/// loopback addresses: its interface and its subject hold the virtual MAC; its own addresses a
/// loopback and a link-local one of each family; and a neighbour seen by its virtual MAC and its
/// link-local addresses. The virtual MACs are of the made-up form, and the addresses of the
/// made-up ranges, as the anonymizer reads them as real.
fn of_classes() -> Vec<Observation> {
    use core_model::kinds;
    let own = |address: &str| {
        Address {
            address: address.into(),
            interface_index: 1,
            prefix_length: 8,
        }
        .encode_to_vec()
    };
    let mut observations: Vec<_> = [
        (
            kinds::INTERFACE,
            Interface {
                index: 1,
                name: "eth1".into(),
                mac: VRRP_MAC.into(),
                ..Interface::default()
            }
            .encode_to_vec(),
        ),
        (kinds::NET_ADDRESS, own("127.0.0.7")),
        (kinds::NET_ADDRESS, own("::1")),
        (kinds::NET_ADDRESS, own("169.254.0.8")),
        (kinds::NET_ADDRESS, own("fe80::8")),
        (kinds::NET_ADDRESS, own("127.0.0.7")),
        (
            kinds::NEIGHBOR,
            Neighbor {
                management_addresses: vec!["169.254.0.7".into(), "fe80::7".into()],
                chassis_id: "00:00:5e:00:01:08".into(),
                ..Neighbor::default()
            }
            .encode_to_vec(),
        ),
    ]
    .into_iter()
    .map(|(kind, payload)| with(kind, payload))
    .collect();
    for observation in &mut observations {
        observation
            .subject
            .push(Identifier::of(core_model::kinds::identifier::MAC, VRRP_MAC));
    }
    observations
}

// Verifies: Q-6
/// A router group's virtual MAC is made up as a VRRP one, a link-local address as a link-local
/// one, and a loopback address as a loopback one, each numbered from 1 within its class, the same
/// value by the same made-up one; `::1` stays; and the check finds none of them.
#[test]
fn a_recording_makes_up_each_value_within_its_class() {
    use core_model::kinds;
    let made = anonymize(&of_classes()).unwrap();
    assert_eq!(suspicious(&made), Vec::<String>::new());
    let [interface] = of_kind::<Interface>(&made, kinds::INTERFACE)
        .try_into()
        .unwrap();
    assert_eq!(interface.mac, "00:00:5e:00:01:01");
    assert!(
        made.iter()
            .all(|o| o.subject.iter().any(|i| i.value == "00:00:5e:00:01:01"))
    );
    let own: Vec<_> = of_kind::<Address>(&made, kinds::NET_ADDRESS)
        .into_iter()
        .map(|a| a.address)
        .collect();
    assert_eq!(
        own,
        ["127.0.0.1", "::1", "169.254.0.1", "fe80::1", "127.0.0.1"]
    );
    let [neighbour] = of_kind::<Neighbor>(&made, kinds::NEIGHBOR)
        .try_into()
        .unwrap();
    assert_eq!(neighbour.management_addresses, ["169.254.0.2", "fe80::2"]);
    assert_eq!(neighbour.chassis_id, "00:00:5e:00:01:02");
}

// Verifies: Q-6
/// A link-local or a loopback address outside the range the anonymizer makes up is found: one of
/// RFC 3927's own range, an IPv6 one outside `fe80::/112`, one of an interface ID made from a MAC
/// by RFC 4291, found as that MAC, and a loopback one outside `127.0.0.0/24`.
#[test]
fn the_check_finds_a_link_local_or_a_loopback_address_not_made_up() {
    use core_model::kinds;
    let mut made = anonymize(&of_classes()).unwrap();
    let neighbour = made.pop().unwrap();
    let mut entry = Neighbor::decode(neighbour.payload.as_slice()).unwrap();
    entry.management_addresses = vec![
        "169.254.1.1".into(),
        "fe80::5:7".into(),
        "fe80::200:5eff:fe00:5310".into(),
        "127.1.0.1".into(),
    ];
    let real = with(kinds::NEIGHBOR, entry.encode_to_vec());
    let found = suspicious(&[real]).join("\n");
    for shape in [
        "the IPv4 address 169.254.1.1",
        "the IPv6 address fe80::5:7",
        "the MAC fe80::200:5eff:fe00:5310",
        "the IPv4 address 127.1.0.1",
    ] {
        assert!(found.contains(shape), "{shape} is not found in:\n{found}");
    }
}

/// What a database stores of a switch that lists its own addresses and sees a neighbour by its
/// management addresses, each as written, IPv4-mapped forms among them.
fn of_addresses(own: &[&str], management: &[&str]) -> Vec<Observation> {
    use core_model::kinds;
    let mut observations: Vec<_> = own
        .iter()
        .map(|&address| {
            let entry = Address {
                address: address.into(),
                interface_index: 1,
                prefix_length: 8,
            };
            with(kinds::NET_ADDRESS, entry.encode_to_vec())
        })
        .collect();
    let neighbour = Neighbor {
        management_addresses: management.iter().map(|&a| a.into()).collect(),
        chassis_id: "00:00:5e:00:01:08".into(),
        ..Neighbor::default()
    };
    observations.push(with(kinds::NEIGHBOR, neighbour.encode_to_vec()));
    observations
}

/// The management addresses of the neighbour of a made-up recording.
fn management_of(made: &[Observation]) -> Vec<String> {
    let [neighbour] = of_kind::<Neighbor>(made, core_model::kinds::NEIGHBOR)
        .try_into()
        .unwrap();
    neighbour.management_addresses
}

// Verifies: Q-6
/// An IPv4-mapped link-local address, which its readers read as the link-local address it embeds,
/// is made up as the IPv4-mapped form of a link-local one in `169.254.0.0/24`, which names no
/// device either; and the check finds nothing.
#[test]
fn a_mapped_link_local_address_is_made_up_as_a_link_local_one() {
    use core_model::kinds::identifier::names_no_device;
    let made = anonymize(&of_addresses(&[], &["::ffff:169.254.0.7"])).unwrap();
    let management = management_of(&made);
    assert_eq!(management, ["::ffff:169.254.0.1"]);
    assert!(names_no_device(&management[0]));
    assert_eq!(suspicious(&made), Vec::<String>::new());
}

// Verifies: Q-6
/// An IPv4-mapped loopback address in a device's own list is made up as the IPv4-mapped form of a
/// loopback one in `127.0.0.0/24`, which the own list leaves out as well; and the check finds
/// nothing.
#[test]
fn a_mapped_loopback_address_is_made_up_as_one_the_own_list_leaves_out() {
    use core_model::kinds;
    let made = anonymize(&of_addresses(&["::ffff:127.0.0.7"], &[])).unwrap();
    let [own] = of_kind::<Address>(&made, kinds::NET_ADDRESS)
        .try_into()
        .unwrap();
    assert_eq!(own.address, "::ffff:127.0.0.1");
    assert!(kinds::identifier::left_out_of_own(&own.address));
    assert_eq!(suspicious(&made), Vec::<String>::new());
}

// Verifies: Q-6
/// The IPv4-mapped unspecified address stays, as the unspecified addresses stay, and names no
/// device; and the check finds nothing.
#[test]
fn the_mapped_unspecified_address_stays() {
    use core_model::kinds::identifier::names_no_device;
    let made = anonymize(&of_addresses(&[], &["::ffff:0.0.0.0"])).unwrap();
    let management = management_of(&made);
    assert_eq!(management, ["::ffff:0.0.0.0"]);
    assert!(names_no_device(&management[0]));
    assert_eq!(suspicious(&made), Vec::<String>::new());
}

// Verifies: Q-6
/// Any other IPv4-mapped address is made up as the IPv4-mapped form of the address made up for the
/// IPv4 address it embeds, so the mapped and the plain form of one address stay one, in
/// `192.0.2.0/24`, numbered after the address of the subject; and the check finds nothing.
#[test]
fn a_mapped_address_is_made_up_as_the_mapped_form_of_its_ipv4_address() {
    let real = ["::ffff:198.51.100.7", "198.51.100.7"];
    let made = anonymize(&of_addresses(&[], &real)).unwrap();
    assert_eq!(management_of(&made), ["::ffff:192.0.2.2", "192.0.2.2"]);
    assert_eq!(suspicious(&made), Vec::<String>::new());
}

// Verifies: Q-6
/// An IPv4-mapped address not made up is found, read as the IPv4 address it embeds.
#[test]
fn the_check_finds_a_mapped_address_not_made_up() {
    let found = suspicious(&of_addresses(&[], &["::ffff:198.51.100.7"])).join("\n");
    assert!(
        found.contains("::ffff:198.51.100.7"),
        "::ffff:198.51.100.7 is not found in:\n{found}"
    );
}

// Verifies: Q-6
/// An IPv4-mapped address not made up and written in hex is found as the IPv6 address it is, not
/// as a MAC by its three groups of four digits.
#[test]
fn the_check_finds_a_mapped_address_in_hex_as_an_address() {
    let found = suspicious(&of_addresses(&[], &["::ffff:c633:6407"])).join("\n");
    assert!(
        found.contains("the IPv6 address ::ffff:c633:6407"),
        "::ffff:c633:6407 is not found as an address in:\n{found}"
    );
}

// Verifies: Q-6
/// A MAC not made up is found beside a made-up IPv4-mapped address of the same value.
#[test]
fn the_check_finds_a_mac_beside_a_made_up_mapped_address() {
    for value in [
        "::ffff:192.0.2.1 aa:bb:cc:dd:ee:ff",
        "aabb.ccdd.eeff ::ffff:192.0.2.1",
    ] {
        let found = suspicious(&of_addresses(&[], &[value])).join("\n");
        assert!(
            found.contains("the MAC"),
            "the MAC of {value} is not found in:\n{found}"
        );
    }
}

// Verifies: Q-6
/// An IPv6 address not made up that ends in `::`, as one whose last groups are zero is written, is
/// found as the IPv6 address it is.
#[test]
fn the_check_finds_an_address_that_ends_in_a_double_colon() {
    let found = suspicious(&of_addresses(&[], &["fe80:1::"])).join("\n");
    assert!(
        found.contains("the IPv6 address fe80:1::"),
        "fe80:1:: is not found as an address in:\n{found}"
    );
}

// Verifies: Q-6
/// An address not made up is found after a made-up one in the same value, IPv4 and IPv6 alike.
#[test]
fn the_check_finds_an_address_after_a_made_up_one() {
    for (value, shape) in [
        ("192.0.2.1 198.51.100.1", "the IPv4 address 198.51.100.1"),
        ("2001:db8::1 fe80::5:7", "the IPv6 address fe80::5:7"),
    ] {
        let found = suspicious(&of_addresses(&[], &[value])).join("\n");
        assert!(found.contains(shape), "{shape} is not found in:\n{found}");
    }
}

// Verifies: Q-6
/// The made-up forms of an address that ends in `::` are found as nothing: the check finds what it
/// finds of the same observations without them.
#[test]
fn the_check_finds_nothing_in_a_made_up_address_that_ends_in_a_double_colon() {
    let without = suspicious(&of_addresses(&[], &[]));
    for value in ["2001:db8::", "::", "fe80::", "2001:db8:: 192.0.2.1"] {
        let found = suspicious(&of_addresses(&[], &[value]));
        assert_eq!(found, without, "{value} is found");
    }
}

// Verifies: Q-6
/// A word that `::` follows is still found as what it is without it: an IPv4 address, a full IPv6
/// address, or the piece of a MAC.
#[test]
fn the_check_finds_an_address_that_a_double_colon_follows() {
    for (value, shape) in [
        ("198.51.100.1::", "the IPv4 address 198.51.100.1"),
        ("198.51.100.1:: 192.0.2.1", "the IPv4 address 198.51.100.1"),
        (
            "fe80:1:2:3:4:5:6:7::",
            "the IPv6 address fe80:1:2:3:4:5:6:7",
        ),
        ("aa.bb.cc:: dd.ee.ff", "the MAC aa.bb.cc:: dd.ee.ff"),
    ] {
        let found = suspicious(&of_addresses(&[], &[value])).join("\n");
        assert!(found.contains(shape), "{shape} is not found in:\n{found}");
    }
}

// Verifies: Q-6
/// An IPv6 address not made up that ends in `::` and one or more of `.` and `-`, as at the end of a
/// sentence, is found as the IPv6 address that ends in `::`.
#[test]
fn the_check_finds_an_address_whose_double_colon_a_sign_follows() {
    for value in [
        "fe80:1::.",
        "fe80:1::-",
        "fe80:1::.-",
        "fe80:1::-. 192.0.2.1",
    ] {
        let found = suspicious(&of_addresses(&[], &[value])).join("\n");
        assert!(
            found.contains("the IPv6 address fe80:1::"),
            "fe80:1:: of {value} is not found as an address in:\n{found}"
        );
    }
}

// Verifies: Q-6
/// The made-up forms of an address whose `::` one or more of `.` and `-` follow are found as
/// nothing: the check finds what it finds of the same observations without them.
#[test]
fn the_check_finds_nothing_in_a_made_up_address_whose_double_colon_a_sign_follows() {
    let without = suspicious(&of_addresses(&[], &[]));
    for value in [
        "2001:db8::.",
        "fe80::-",
        "::.",
        "::-.",
        "2001:db8::.- 192.0.2.1",
    ] {
        let found = suspicious(&of_addresses(&[], &[value]));
        assert_eq!(found, without, "{value} is found");
    }
}

// Verifies: Q-6
/// A word that `::` and one or more of `.` and `-` follow is still found as what it is without
/// them: an IPv4 address, a full IPv6 address, or the piece of a MAC.
#[test]
fn the_check_finds_an_address_that_a_double_colon_and_a_sign_follow() {
    for (value, shape) in [
        ("198.51.100.1::.", "the IPv4 address 198.51.100.1"),
        (
            "198.51.100.1::-. 192.0.2.1",
            "the IPv4 address 198.51.100.1",
        ),
        (
            "fe80:1:2:3:4:5:6:7::-",
            "the IPv6 address fe80:1:2:3:4:5:6:7",
        ),
        ("aa.bb.cc::. dd.ee.ff", "the MAC aa.bb.cc::. dd.ee.ff"),
    ] {
        let found = suspicious(&of_addresses(&[], &[value])).join("\n");
        assert!(found.contains(shape), "{shape} is not found in:\n{found}");
    }
}

// Verifies: Q-6
/// A word with a third `:` after its `::`, such as `fe80:1:::` or `fe80:1::.:`, is found as
/// nothing: the check finds what it finds of the same observations without it.
#[test]
fn the_check_finds_nothing_in_a_word_whose_double_colon_a_third_colon_follows() {
    let without = suspicious(&of_addresses(&[], &[]));
    for value in ["fe80:1:::", "fe80:1::.:"] {
        let found = suspicious(&of_addresses(&[], &[value]));
        assert_eq!(found, without, "{value} is found");
    }
}

// Verifies: Q-6
/// The made-up virtual MACs are `00:00:5e:00:01:01` to `00:00:5e:00:01:ff`, the 255 virtual MACs
/// that VRRP for IPv4 has; one more is refused, not wrapped.
#[test]
fn anonymizing_refuses_more_virtual_macs_than_it_makes_up() {
    use core_model::kinds;
    use core_model::schema::topology::forwarding::v1::Forwarding;
    let entries = |count: u16| -> Vec<Observation> {
        (0..count)
            .map(|n| {
                let entry = Forwarding {
                    mac: format!("00:00:5e:00:01:{n:02x}"),
                    ..Forwarding::default()
                };
                with(kinds::FORWARDING, entry.encode_to_vec())
            })
            .collect()
    };
    let made = anonymize(&entries(255)).unwrap();
    let last = of_kind::<Forwarding>(&made, kinds::FORWARDING)
        .pop()
        .unwrap();
    assert_eq!(last.mac, "00:00:5e:00:01:ff");
    assert_eq!(
        anonymize(&entries(256)),
        Err(RecordingError(
            "more virtual MACs than the 255 that VRRP for IPv4 has".into()
        ))
    );
}

/// The MAC address of an aggregate's partner system, of the documentation range of RFC 7042.
const PARTNER_MAC: &str = "00:00:5e:00:53:20";

/// What a database stores of the bridge of the switch of `entries`: two VLANs, one of them listed
/// twice by its name, and one without a name; a bridge port, and one without a state; a port of an
/// aggregate whose partner system is given, and one without; a spanning tree whose designated root
/// is the switch's own MAC address, as its interfaces hold it, and one without a version and a
/// designated root; and a failure of each step of the four kinds.
fn bridge_entries() -> Vec<Observation> {
    use core_model::kinds;
    use core_model::schema::collect::failure::v1::Failure;
    use core_model::schema::inventory::aggregate_port::v1::AggregatePort;
    use core_model::schema::inventory::bridge_port::v1::BridgePort;
    use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
    use core_model::schema::inventory::vlan::v1::Vlan;
    let vlan = |vlan: u32, name: &str| Vlan {
        vlan,
        name: name.into(),
        status: "permanent".into(),
    };
    let aggregate = |interface_index: u32, partner: &str| AggregatePort {
        interface_index,
        aggregate_index: 1000,
        partner_system: partner.into(),
    };
    let failure = |step: &str| Failure {
        target: SWITCH.into(),
        step: step.into(),
        reason: String::new(),
        answered: true,
    };
    let mut observations = entries();
    let payloads = [
        (kinds::VLAN, vlan(10, "Office floor").encode_to_vec()),
        (kinds::VLAN, vlan(20, "Guests").encode_to_vec()),
        (kinds::VLAN, vlan(30, "Office floor").encode_to_vec()),
        (kinds::VLAN, vlan(40, "").encode_to_vec()),
        (
            kinds::BRIDGE_PORT,
            BridgePort {
                bridge_port: 5,
                interface_index: 7,
                tagged: vec![20, 30],
                untagged: vec![10],
                native_vlan: 10,
                state: "forwarding".into(),
            }
            .encode_to_vec(),
        ),
        (
            kinds::BRIDGE_PORT,
            BridgePort {
                bridge_port: 6,
                interface_index: 8,
                ..BridgePort::default()
            }
            .encode_to_vec(),
        ),
        (
            kinds::AGGREGATE_PORT,
            aggregate(1, PARTNER_MAC).encode_to_vec(),
        ),
        (kinds::AGGREGATE_PORT, aggregate(5, "").encode_to_vec()),
        (
            kinds::SPANNING_TREE,
            SpanningTree {
                version: "rapid".into(),
                priority: 32_768,
                root_priority: 4096,
                root_mac: SWITCH_MAC.into(),
                root_cost: 20_000,
                root_port: 5,
                root_interface_index: 7,
            }
            .encode_to_vec(),
        ),
        (
            kinds::SPANNING_TREE,
            SpanningTree {
                priority: 32_768,
                ..SpanningTree::default()
            }
            .encode_to_vec(),
        ),
        (kinds::FAILURE, failure("vlans").encode_to_vec()),
        (kinds::FAILURE, failure("bridge-ports").encode_to_vec()),
        (kinds::FAILURE, failure("aggregates").encode_to_vec()),
        (kinds::FAILURE, failure("spanning-tree").encode_to_vec()),
    ];
    for (kind, payload) in payloads {
        let mut observation = observations[0].clone();
        observation.id = format!("scout/run-1/{SWITCH}/{}", observations.len());
        observation.kind = Some(Kind::of(kind.0, kind.1));
        observation.payload = payload;
        observations.push(observation);
    }
    observations
}

// Verifies: Q-6
/// A VLAN's name is made up by `vlan-1` on, the same name by the same made-up one; the designated
/// root and the partner system are made up as every MAC address is, so the root that is the
/// switch's own MAC address holds the made-up MAC address of its interfaces; the numbers, the
/// statuses, the state, and the version stay; and a failure of each of the four steps is kept.
#[test]
fn a_recording_makes_up_the_names_and_the_macs_of_the_bridge_entries() {
    use core_model::kinds;
    use core_model::schema::inventory::aggregate_port::v1::AggregatePort;
    use core_model::schema::inventory::bridge_port::v1::BridgePort;
    use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
    use core_model::schema::inventory::vlan::v1::Vlan;
    let real = bridge_entries();
    let made = anonymize(&real).unwrap();
    assert_eq!(suspicious(&made), Vec::<String>::new());
    let vlans: Vec<_> = of_kind::<Vlan>(&made, kinds::VLAN)
        .into_iter()
        .map(|v| (v.vlan, v.name, v.status))
        .collect();
    let permanent = || String::from("permanent");
    assert_eq!(
        vlans,
        [
            (10, "vlan-1".into(), permanent()),
            (20, "vlan-2".into(), permanent()),
            (30, "vlan-1".into(), permanent()),
            (40, String::new(), permanent()),
        ]
    );
    let bridge_ports = of_kind::<BridgePort>(&real, kinds::BRIDGE_PORT);
    assert_eq!(
        of_kind::<BridgePort>(&made, kinds::BRIDGE_PORT),
        bridge_ports
    );
    let aggregates = of_kind::<AggregatePort>(&made, kinds::AGGREGATE_PORT);
    assert_eq!(
        aggregates,
        [
            AggregatePort {
                interface_index: 1,
                aggregate_index: 1000,
                partner_system: "02:00:00:00:00:03".into(),
            },
            AggregatePort {
                interface_index: 5,
                aggregate_index: 1000,
                partner_system: String::new(),
            },
        ]
    );
    let mut trees = of_kind::<SpanningTree>(&real, kinds::SPANNING_TREE);
    // The switch's own MAC address is made up as at its interfaces; an empty root stays empty.
    trees[0].root_mac = of_kind::<Interface>(&made, kinds::INTERFACE)[0].mac.clone();
    assert_eq!(of_kind::<SpanningTree>(&made, kinds::SPANNING_TREE), trees);
    let failures = |observations: &[Observation]| -> Vec<_> {
        use core_model::schema::collect::failure::v1::Failure;
        of_kind::<Failure>(observations, kinds::FAILURE)
            .into_iter()
            .map(|f| f.step)
            .collect()
    };
    assert_eq!(failures(&made), failures(&real));
    // The recording shows each entry decoded, and holds none of the values given.
    let rendered = render("test", &made);
    assert!(rendered.contains("name: \"vlan-2\""), "{rendered}");
    for given in ["Office floor", "Guests", SWITCH_MAC, PARTNER_MAC] {
        assert!(!rendered.contains(given), "{given} in:\n{rendered}");
    }
}

// Verifies: Q-6
/// A VLAN's name not made up, a designated root or a partner system that is a real MAC address,
/// and a VLAN's status, a bridge port's state, or a spanning tree's version of another shape than
/// a word are found.
#[test]
fn the_check_finds_a_bridge_entry_not_made_up() {
    use core_model::kinds;
    use core_model::schema::inventory::aggregate_port::v1::AggregatePort;
    use core_model::schema::inventory::bridge_port::v1::BridgePort;
    use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
    use core_model::schema::inventory::vlan::v1::Vlan;
    let vlan = |name: &str, status: &str| {
        let vlan = Vlan {
            vlan: 10,
            name: name.into(),
            status: status.into(),
        };
        with(kinds::VLAN, vlan.encode_to_vec())
    };
    let state = BridgePort {
        state: "Forwarding".into(),
        ..BridgePort::default()
    };
    let partner = AggregatePort {
        partner_system: PARTNER_MAC.into(),
        ..AggregatePort::default()
    };
    let tree = SpanningTree {
        version: "rstp 2".into(),
        root_mac: ENDPOINT_MAC.into(),
        ..SpanningTree::default()
    };
    // A made-up name and a word are admitted.
    let made = anonymize(&[vlan("Office", "permanent")]).unwrap();
    assert_eq!(suspicious(&made), Vec::<String>::new());
    let found = suspicious(&[
        vlan("Office", "permanent"),
        vlan("vlan-0", "Active"),
        with(kinds::BRIDGE_PORT, state.encode_to_vec()),
        with(kinds::AGGREGATE_PORT, partner.encode_to_vec()),
        with(kinds::SPANNING_TREE, tree.encode_to_vec()),
    ])
    .join("\n");
    for shape in [
        "the VLAN name \"Office\"",
        "the VLAN name \"vlan-0\"",
        "the VLAN status \"Active\"",
        "the bridge port state \"Forwarding\"",
        "the MAC 00:00:5e:00:53:20",
        "the spanning tree version \"rstp 2\"",
        "the MAC 00:00:5e:00:53:01",
    ] {
        assert!(found.contains(shape), "{shape} is not found in:\n{found}");
    }
}
