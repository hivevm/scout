use std::collections::HashMap;

use core_model::topology::{Location, Topology};
use core_model::{Device, DeviceId, Observation};

/// A domain module: derives results from its input alone, without I/O, a clock, or randomness
/// (ARC-ports-and-adapters §9). It is internal, not a port.
pub trait Deriver: Send + Sync {
    /// The name of the module, which keeps its results apart from other modules'.
    fn name(&self) -> &'static str;

    /// Derives the results of one scope from its observations and its own earlier results there
    /// (API-subject-data-ends-after-absence §13), and from the devices in its input
    /// (ARC-topology-derives-after-the-inventory §2). The same input derives the same results (§5).
    fn derive(&self, input: &DeriveInput) -> Derived;
}

/// What a domain module derives from.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DeriveInput {
    /// The scope the observations belong to.
    pub scope: String,
    /// The stored observations of that scope.
    pub observations: Vec<Observation>,
    /// The results the same module last committed for the same derive scope, empty where it
    /// committed none (API-subject-data-ends-after-absence §10).
    pub earlier: Derived,
    /// The devices every module before this one derived for the same scope in the same unit of
    /// work, in the order of the modules (ARC-topology-derives-after-the-inventory §2).
    pub devices: Vec<Device>,
}

/// The results of one domain module for one scope, replaced as a whole.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeriveScope {
    /// The module that derived them.
    pub module: String,
    /// The scope they were derived for.
    pub scope: String,
}

/// What a domain module derived.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Derived {
    /// The devices.
    pub devices: Vec<Device>,
    /// The topology: links, placeholders, ports, and loop hints
    /// (ARC-topology-derives-after-the-inventory §1), and the latest locations and the moves of
    /// the endpoints (ARC-moves-kept-by-the-topology).
    pub topology: Topology,
}

/// Stamps the latest locations a derivation stores (ARC-moves-kept-by-the-topology §2), for each
/// adapter of the repository alike:
///
/// - a location left keeps the stamp of the latest location of the same device in `before`, the
///   results it replaces, where that was left with a stamp, the first such where `before` holds
///   several; else it takes `now_ms`;
/// - a location placed has no stamp.
///
/// It reads no stamp from `locations`, and examines each location of `before` once.
pub fn stamp(locations: &mut [Location], before: &[Location], now_ms: i64) {
    let mut stamps: HashMap<&DeviceId, i64> = HashMap::new();
    for earlier in before {
        #[cfg(test)]
        probes::count();
        if let (false, Some(left_ms)) = (earlier.placed, earlier.left_ms) {
            stamps.entry(&earlier.device).or_insert(left_ms);
        }
    }
    for location in locations {
        location.left_ms = if location.placed {
            None
        } else {
            #[cfg(test)]
            probes::count();
            Some(stamps.get(&location.device).copied().unwrap_or(now_ms))
        };
    }
}

/// The earlier locations `stamp` examined, or one per lookup of an index in their place, counted
/// in the tests alone (Q-5).
#[cfg(test)]
mod probes {
    use std::cell::Cell;

    thread_local! {
        /// The earlier locations `stamp` examined.
        pub(super) static EXAMINED: Cell<usize> = const { Cell::new(0) };
    }

    /// Counts one earlier location examined, or one lookup of an index.
    pub(super) fn count() {
        EXAMINED.with(|c| c.set(c.get() + 1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn location(device: &str, placed: bool, left_ms: Option<i64>) -> Location {
        Location {
            device: DeviceId(device.into()),
            placed,
            left_ms,
            ..Location::default()
        }
    }

    // Verifies: ARC-moves-kept-by-the-topology §2
    #[test]
    fn a_location_left_keeps_the_stamp_of_the_first_earlier_one_left_with_a_stamp() {
        let before = [
            location("d1", true, Some(1)),
            location("d1", false, None),
            location("d1", false, Some(3)),
            location("d1", false, Some(4)),
        ];
        let mut locations = [location("d1", false, None)];
        stamp(&mut locations, &before, 9);
        assert_eq!(locations[0].left_ms, Some(3));
    }

    /// The earlier locations `stamp` examined over `count` devices, each left now and once
    /// before, after asserting that each kept its earlier stamp.
    fn examined(count: usize) -> usize {
        let before: Vec<Location> = (0..count)
            .map(|i| location(&format!("d{i}"), false, Some(i as i64)))
            .collect();
        let mut locations: Vec<Location> = (0..count)
            .map(|i| location(&format!("d{i}"), false, None))
            .collect();
        probes::EXAMINED.set(0);
        stamp(&mut locations, &before, -1);
        assert!(
            locations
                .iter()
                .enumerate()
                .all(|(i, l)| l.left_ms == Some(i as i64))
        );
        probes::EXAMINED.get()
    }

    // Verifies: Q-5
    #[test]
    fn stamping_twice_the_locations_examines_at_most_two_and_a_half_times_the_earlier_ones() {
        let small = examined(50);
        let large = examined(100);
        assert!(
            small > 0 && large * 2 <= small * 5,
            "{small} earlier locations examined for 50 devices, {large} for 100"
        );
    }
}
