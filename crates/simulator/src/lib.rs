//! The simulated devices of the load test: a network of `n` devices on consecutive loopback
//! addresses, each with its system group, four interfaces, and LLDP neighbours that are other
//! devices of the network, generated from a seed so that two runs see the same data.
//!
//! The devices form a ring, each device's `ge1` facing the next device's `ge2`, and a chord, each
//! device's `ge3` facing the `ge4` of the device `stride` places on. The seed picks the stride and
//! goes into each device's engine ID. Every link is reported from both of its ends.
//!
//! A network of `k` endpoints per device gives each device `k` access ports after the four, `ge5`
//! on, each with one endpoint, whose MAC address and IPv4 address are made from the seed and the
//! device's place. Each such device serves a forwarding table, BRIDGE-MIB's, that holds its own
//! MAC address as `self`, the MAC address of each LLDP neighbour learned at the port that faces
//! it, a neighbour reported at two ports, as in a ring of two, at the first alone, and its
//! endpoints learned at their access ports, so that the table grows with the endpoints and not
//! with the network; and a resolution table, IP-MIB's, that resolves the address of each of its
//! endpoints. A network of no endpoints serves no table.
//!
//! [`recording`] writes and reads the recording of a real device, anonymized, which the tests of
//! the domain modules derive from.

use std::net::Ipv4Addr;

use adapter_snmp::simulator::{Bridge, Device, Neighbour, Objects, Resolver};

pub mod recording;

/// The interfaces of every device, by their index and name.
const PORTS: [&str; 4] = ["ge1", "ge2", "ge3", "ge4"];

/// Why a network cannot be generated.
#[derive(Debug, PartialEq, Eq)]
pub enum NetworkError {
    /// The devices would leave `127.0.0.0/8`, or start at its first or its broadcast address.
    OutsideLoopback,
}

impl std::fmt::Display for NetworkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the devices must lie within 127.0.0.1-127.255.255.254")
    }
}

impl std::error::Error for NetworkError {}

/// A generated network: each device's address and the device.
#[derive(Debug)]
pub struct Network {
    /// The devices, by their address, in the order of their addresses.
    pub devices: Vec<(Ipv4Addr, Device)>,
    /// The places from a device to the device its `ge3` faces.
    pub stride: usize,
    /// The tables of each device, in the order of `devices`; none in a network of no endpoints.
    pub tables: Vec<Option<Tables>>,
}

/// The forwarding and the resolution table of a device.
#[derive(Debug)]
pub struct Tables {
    /// The device's own MAC address, which its forwarding table holds as `self`.
    pub own: [u8; 6],
    /// Its forwarding table of learned entries, with the map of its bridge ports.
    pub bridge: Bridge,
    /// Its resolution table.
    pub resolver: Resolver,
}

impl Network {
    /// Each device's address and the objects it serves: its own, and those of its tables.
    #[must_use]
    pub fn objects(&self) -> Vec<(Ipv4Addr, Objects)> {
        self.devices
            .iter()
            .zip(&self.tables)
            .map(|((address, device), tables)| {
                let mut objects = device.objects();
                if let Some(tables) = tables {
                    objects.extend(tables.bridge.objects_owning(tables.own));
                    objects.extend(tables.resolver.objects());
                }
                (*address, objects)
            })
            .collect()
    }
}

/// The network of `count` devices from `first` on, with `endpoints` endpoints per device,
/// generated from `seed`.
///
/// # Errors
///
/// Fails where the addresses leave the loopback range.
pub fn network(
    count: usize,
    first: Ipv4Addr,
    seed: u64,
    endpoints: u8,
) -> Result<Network, NetworkError> {
    let start = u32::from(first);
    let last = u32::try_from(count)
        .ok()
        .and_then(|n| start.checked_add(n.saturating_sub(1)))
        .ok_or(NetworkError::OutsideLoopback)?;
    let loopback =
        u32::from(Ipv4Addr::new(127, 0, 0, 1))..=u32::from(Ipv4Addr::new(127, 255, 255, 254));
    if count > 0 && !(loopback.contains(&start) && loopback.contains(&last)) {
        return Err(NetworkError::OutsideLoopback);
    }
    let mut random = SplitMix(seed);
    // A chord of a stride from 2 to below half the ring faces neither neighbour on the ring nor
    // the device its other chord faces; a network too small for one has none.
    let stride = if count >= 5 {
        2 + usize::try_from(random.next() % u64::try_from((count - 1) / 2 - 1).unwrap_or(1))
            .unwrap_or(0)
    } else {
        0
    };
    // The salt of the MAC and IPv4 addresses of the tables, drawn after the stride.
    let salt = random.next();
    let address = |i: usize| Ipv4Addr::from(start + u32::try_from(i).unwrap_or(0));
    let name = |i: usize| format!("sim-{i}");
    let devices = (0..count)
        .map(|i| {
            let facing = |local: u32, other: usize, port: &str| Neighbour {
                local_port: local,
                port: port.to_owned(),
                name: name(other),
                address: address(other),
            };
            let neighbours = faces(count, stride, i)
                .into_iter()
                .map(|(local, other, port)| facing(local, other, port))
                .collect();
            let device = Device {
                name: name(i),
                engine_id: [
                    &b"\x80\x00\x1f\x88\x04"[..],
                    format!("sim-{seed}-{i}").as_bytes(),
                ]
                .concat(),
                interfaces: (1u32..)
                    .zip(PORTS.map(str::to_owned))
                    .chain((5..5 + u32::from(endpoints)).map(|n| (n, format!("ge{n}"))))
                    .collect(),
                neighbours,
            };
            (address(i), device)
        })
        .collect();
    let tables = (0..count)
        .map(|i| (endpoints > 0).then(|| tables(count, stride, i, endpoints, salt)))
        .collect();
    Ok(Network {
        devices,
        stride,
        tables,
    })
}

/// The LLDP neighbours of the device at place `i` of `count`, each by the local port that faces
/// it, its place, and its port that faces back: the ring, and the chord of `stride` where it is
/// above 0.
fn faces(count: usize, stride: usize, i: usize) -> Vec<(u32, usize, &'static str)> {
    let mut faces = Vec::new();
    if count >= 2 {
        faces.push((1, (i + 1) % count, "ge2"));
        faces.push((2, (i + count - 1) % count, "ge1"));
    }
    if stride > 0 {
        faces.push((3, (i + stride) % count, "ge4"));
        faces.push((4, (i + count - stride) % count, "ge3"));
    }
    faces
}

/// The MAC address of the device at place `i`, `0` for the device itself and `e` for its
/// endpoint `e`: locally administered and unicast, its second octet from the salt.
fn mac(salt: u64, i: usize, e: u8) -> [u8; 6] {
    let [.., a, b, c] = u32::try_from(i).unwrap_or(0).to_be_bytes();
    [0x02, salt.to_le_bytes()[0], a, b, c, e]
}

/// The tables of the device at place `i` of `count`, with the chord of `stride`, and `endpoints`
/// endpoints at its ports from `ge5` on.
fn tables(count: usize, stride: usize, i: usize, endpoints: u8, salt: u64) -> Tables {
    // Each neighbour at the port that faces it, one reported at two ports at the first alone.
    let mut learned: Vec<([u8; 6], u32)> = Vec::new();
    for (port, other, _) in faces(count, stride, i) {
        let other = mac(salt, other, 0);
        if learned.iter().all(|(m, _)| *m != other) {
            learned.push((other, port));
        }
    }
    learned.extend((1..=endpoints).map(|e| (mac(salt, i, e), 4 + u32::from(e))));
    let bridge = Bridge {
        ports: (1..=4 + u32::from(endpoints)).map(|p| (p, p)).collect(),
        learned,
    };
    // From 10.0.0.0/8, each endpoint of the network an address of its own below 2^24 of them.
    let base = salt >> 40;
    let resolver = Resolver {
        physical: (1..=endpoints)
            .map(|e| {
                let place = u64::try_from(i).unwrap_or(0);
                let n = base + place * u64::from(endpoints) + u64::from(e);
                let host = u32::try_from(n & 0x00ff_ffff).unwrap_or(0);
                let address = Ipv4Addr::from(0x0a00_0000 | host);
                (4 + u32::from(e), address.into(), mac(salt, i, e))
            })
            .collect(),
        media: Vec::new(),
    };
    Tables {
        own: mac(salt, i, 0),
        bridge,
        resolver,
    }
}

/// SplitMix64 of Steele, Lea, and Flood, *Fast splittable pseudorandom number generators*
/// (OOPSLA 2014): enough to spread a seed, and the same on every platform.
struct SplitMix(u64);

impl SplitMix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: Ipv4Addr = Ipv4Addr::new(127, 1, 0, 1);

    fn neighbours(network: &Network) -> Vec<Vec<(u32, String, Ipv4Addr)>> {
        network
            .devices
            .iter()
            .map(|(_, d)| {
                d.neighbours
                    .iter()
                    .map(|n| (n.local_port, n.port.clone(), n.address))
                    .collect()
            })
            .collect()
    }

    #[test]
    fn the_same_seed_gives_the_same_network_and_another_seed_another() {
        let one = network(1_000, FIRST, 7, 0).unwrap();
        let two = network(1_000, FIRST, 7, 0).unwrap();
        assert_eq!(neighbours(&one), neighbours(&two));
        assert_eq!(
            one.devices
                .iter()
                .map(|(_, d)| d.objects())
                .collect::<Vec<_>>(),
            two.devices
                .iter()
                .map(|(_, d)| d.objects())
                .collect::<Vec<_>>()
        );
        let other = network(1_000, FIRST, 8, 0).unwrap();
        assert_ne!(one.devices[0].1.engine_id, other.devices[0].1.engine_id);
    }

    #[test]
    fn every_neighbour_is_a_device_of_the_network_that_reports_the_link_back() {
        let network = network(50, FIRST, 3, 0).unwrap();
        assert!((2..25).contains(&network.stride), "{}", network.stride);
        let by_address: std::collections::BTreeMap<_, _> =
            network.devices.iter().map(|(a, d)| (*a, d)).collect();
        for (address, device) in &network.devices {
            assert_eq!(device.neighbours.len(), 4);
            for neighbour in &device.neighbours {
                let other = by_address[&neighbour.address];
                assert_eq!(neighbour.name, other.name);
                let local = &PORTS[usize::try_from(neighbour.local_port).unwrap() - 1];
                assert!(
                    other
                        .neighbours
                        .iter()
                        .any(|back| back.address == *address && back.port == *local),
                    "{} {local} is not reported back by {}",
                    device.name,
                    other.name
                );
            }
        }
    }

    // Verifies: G-9 G-10
    /// Each device of five learns the next device at `ge1`, the one before at `ge2`, the devices of
    /// its chord at `ge3` and `ge4`, and its endpoints at `ge5` and `ge6`, which its bridge ports
    /// map to one to one, and no other device; it resolves an address of 10.0.0.0/8 to each
    /// endpoint, the endpoints of the network on consecutive ones.
    #[test]
    fn each_device_learns_its_neighbours_at_the_port_that_faces_them() {
        let network = network(5, FIRST, 3, 2).unwrap();
        assert_eq!(network.stride, 2);
        let tables: Vec<&Tables> = network.tables.iter().map(|t| t.as_ref().unwrap()).collect();
        let v4 = |address: &std::net::IpAddr| match address {
            std::net::IpAddr::V4(v4) => u32::from(*v4),
            std::net::IpAddr::V6(v6) => panic!("{v6} is no IPv4 address"),
        };
        let first = v4(&tables[0].resolver.physical[0].1);
        for (i, own) in tables.iter().enumerate() {
            let at = |d: usize, port: u32| (tables[(i + d) % 5].own, port);
            let endpoints: Vec<_> = own.resolver.physical.iter().map(|e| e.2).collect();
            let mut expected = vec![
                at(1, 1),
                at(4, 2),
                at(2, 3),
                at(3, 4),
                (endpoints[0], 5),
                (endpoints[1], 6),
            ];
            let mut learned = own.bridge.learned.clone();
            learned.sort_unstable();
            expected.sort_unstable();
            assert_eq!(learned, expected, "{i}");
            assert_eq!(
                own.bridge.ports,
                (1..=6).map(|p| (p, p)).collect::<Vec<_>>()
            );
            assert_eq!(
                network.devices[i].1.interfaces[4..],
                [(5, "ge5".into()), (6, "ge6".into())]
            );
            for (e, (port, address, mac)) in own.resolver.physical.iter().enumerate() {
                assert_eq!(*port, 5 + u32::try_from(e).unwrap());
                assert!(mac[0] & 1 == 0 && *mac != own.own, "{mac:x?}");
                let n = u32::try_from(i * 2 + e).unwrap();
                assert_eq!(v4(address), 0x0a00_0000 | ((first + n) & 0x00ff_ffff));
            }
        }
    }

    /// Each device learns a device at the port where LLDP reports it, and a device reported at
    /// two ports, as in a ring of two, at the first of them alone.
    #[test]
    fn each_device_learns_a_device_where_lldp_reports_it() {
        let ring = network(2, FIRST, 3, 1).unwrap();
        let [Some(one), Some(two)] = &ring.tables[..] else {
            panic!("a ring of two has two tables");
        };
        assert_eq!(one.bridge.learned[..1], [(two.own, 1)]);
        assert_eq!(two.bridge.learned[..1], [(one.own, 1)]);
        for count in [2, 3, 4, 7, 50] {
            let network = network(count, FIRST, 3, 1).unwrap();
            let own: Vec<_> = network
                .tables
                .iter()
                .map(|t| t.as_ref().unwrap().own)
                .collect();
            for ((_, device), tables) in network.devices.iter().zip(&network.tables) {
                let mut expected: Vec<([u8; 6], u32)> = Vec::new();
                for neighbour in &device.neighbours {
                    let place = network
                        .devices
                        .iter()
                        .position(|(a, _)| *a == neighbour.address);
                    let mac = own[place.unwrap()];
                    if expected.iter().all(|(m, _)| *m != mac) {
                        expected.push((mac, neighbour.local_port));
                    }
                }
                let learned = &tables.as_ref().unwrap().bridge.learned;
                assert_eq!(
                    learned[..learned.len() - 1],
                    expected,
                    "{count} {}",
                    device.name
                );
            }
        }
    }

    /// Each forwarding table of a network of 1,000 devices with 2 endpoints each holds at most
    /// four devices and its two endpoints.
    #[test]
    fn each_table_of_a_large_network_holds_its_neighbours_alone() {
        let network = network(1_000, FIRST, 3, 2).unwrap();
        for tables in &network.tables {
            let tables = tables.as_ref().unwrap();
            let devices = tables.bridge.learned.iter().filter(|(_, port)| *port <= 4);
            assert!(devices.count() <= 4);
            let access = tables.bridge.learned.iter().filter(|(_, port)| *port > 4);
            assert_eq!(access.count(), 2);
        }
    }

    #[test]
    fn the_addresses_are_consecutive_and_stay_within_loopback() {
        let network = network(3, Ipv4Addr::new(127, 1, 0, 254), 1, 0).unwrap();
        let addresses: Vec<_> = network.devices.iter().map(|(a, _)| a.to_string()).collect();
        assert_eq!(addresses, ["127.1.0.254", "127.1.0.255", "127.1.1.0"]);
        assert_eq!(
            super::network(2, Ipv4Addr::new(127, 255, 255, 254), 1, 0).unwrap_err(),
            NetworkError::OutsideLoopback
        );
        assert_eq!(
            super::network(1, Ipv4Addr::new(10, 0, 0, 1), 1, 0).unwrap_err(),
            NetworkError::OutsideLoopback
        );
    }
}
