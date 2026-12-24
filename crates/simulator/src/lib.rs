//! The simulated devices of the load test: a network of `n` devices on consecutive loopback
//! addresses, each with its system group, four interfaces, and LLDP neighbours that are other
//! devices of the network, generated from a seed so that two runs see the same data.
//!
//! The devices form a ring, each device's `ge1` facing the next device's `ge2`, and a chord, each
//! device's `ge3` facing the `ge4` of the device `stride` places on. The seed picks the stride and
//! goes into each device's engine ID. Every link is reported from both of its ends.
//!
//! [`recording`] writes and reads the recording of a real device, anonymized, which the tests of the
//! domain modules derive from.

use std::net::Ipv4Addr;

use adapter_snmp::simulator::{Device, Neighbour};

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
}

/// The network of `count` devices from `first` on, generated from `seed`.
///
/// # Errors
///
/// Fails where the addresses leave the loopback range.
pub fn network(count: usize, first: Ipv4Addr, seed: u64) -> Result<Network, NetworkError> {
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
            let mut neighbours = Vec::new();
            if count >= 2 {
                neighbours.push(facing(1, (i + 1) % count, "ge2"));
                neighbours.push(facing(2, (i + count - 1) % count, "ge1"));
            }
            if stride > 0 {
                neighbours.push(facing(3, (i + stride) % count, "ge4"));
                neighbours.push(facing(4, (i + count - stride) % count, "ge3"));
            }
            let device = Device {
                name: name(i),
                engine_id: [
                    &b"\x80\x00\x1f\x88\x04"[..],
                    format!("sim-{seed}-{i}").as_bytes(),
                ]
                .concat(),
                interfaces: (1u32..).zip(PORTS.map(str::to_owned)).collect(),
                neighbours,
            };
            (address(i), device)
        })
        .collect();
    Ok(Network { devices, stride })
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
        let one = network(1_000, FIRST, 7).unwrap();
        let two = network(1_000, FIRST, 7).unwrap();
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
        let other = network(1_000, FIRST, 8).unwrap();
        assert_ne!(one.devices[0].1.engine_id, other.devices[0].1.engine_id);
    }

    #[test]
    fn every_neighbour_is_a_device_of_the_network_that_reports_the_link_back() {
        let network = network(50, FIRST, 3).unwrap();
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

    #[test]
    fn the_addresses_are_consecutive_and_stay_within_loopback() {
        let network = network(3, Ipv4Addr::new(127, 1, 0, 254), 1).unwrap();
        let addresses: Vec<_> = network.devices.iter().map(|(a, _)| a.to_string()).collect();
        assert_eq!(addresses, ["127.1.0.254", "127.1.0.255", "127.1.1.0"]);
        assert_eq!(
            super::network(2, Ipv4Addr::new(127, 255, 255, 254), 1).unwrap_err(),
            NetworkError::OutsideLoopback
        );
        assert_eq!(
            super::network(1, Ipv4Addr::new(10, 0, 0, 1), 1).unwrap_err(),
            NetworkError::OutsideLoopback
        );
    }
}
