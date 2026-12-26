use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::Name;

/// A named part of the network that discovery may query: its allowed ranges, its exclusions, and
/// how many neighbour steps a run follows from its starting addresses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    /// Its name.
    pub name: Name,
    /// The ranges a target must lie in.
    pub ranges: Vec<AddressRange>,
    /// The ranges no target may lie in; they win over `ranges`.
    pub exclusions: Vec<AddressRange>,
    /// How many neighbour steps a run follows from its starting addresses; 0 follows none.
    pub hop_limit: u32,
}

impl Scope {
    /// The scope of the name with no ranges, no exclusions, and a hop limit of 0.
    #[must_use]
    pub fn named(name: Name) -> Self {
        Self {
            name,
            ranges: Vec::new(),
            exclusions: Vec::new(),
            hop_limit: 0,
        }
    }
}

/// The addresses of one family from a first to a last, both included, each in its canonical form:
/// an IPv4-mapped address counts as its IPv4 address.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AddressRange {
    first: IpAddr,
    last: IpAddr,
}

impl AddressRange {
    /// The range from `first` to `last` in their canonical form, or `None` if in that form they
    /// differ in family or `last` lies before `first`.
    #[must_use]
    pub fn new(first: IpAddr, last: IpAddr) -> Option<Self> {
        let (first, last) = (first.to_canonical(), last.to_canonical());
        (first.is_ipv4() == last.is_ipv4() && first <= last).then_some(Self { first, last })
    }

    /// Its first address.
    #[must_use]
    pub fn first(&self) -> IpAddr {
        self.first
    }

    /// Its last address.
    #[must_use]
    pub fn last(&self) -> IpAddr {
        self.last
    }

    /// How many addresses it holds, saturated at `u128::MAX` for the whole space of IPv6.
    #[must_use]
    pub fn size(&self) -> u128 {
        (bits(self.last) - bits(self.first)).saturating_add(1)
    }

    /// Whether it holds the address, read in its canonical form.
    #[must_use]
    pub fn contains(&self, address: IpAddr) -> bool {
        let address = address.to_canonical();
        address.is_ipv4() == self.first.is_ipv4() && self.first <= address && address <= self.last
    }

    /// Its addresses in ascending order.
    pub fn addresses(&self) -> impl Iterator<Item = IpAddr> + use<> {
        let v4 = self.first.is_ipv4();
        (bits(self.first)..=bits(self.last)).map(move |n| {
            if v4 {
                IpAddr::V4(Ipv4Addr::from_bits(u32::try_from(n).unwrap_or(u32::MAX)))
            } else {
                IpAddr::V6(Ipv6Addr::from_bits(n))
            }
        })
    }
}

fn bits(address: IpAddr) -> u128 {
    match address {
        IpAddr::V4(v4) => u128::from(v4.to_bits()),
        IpAddr::V6(v6) => v6.to_bits(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    #[test]
    fn a_range_holds_its_ends_and_what_lies_between() {
        let range = AddressRange::new(ip("192.0.2.10"), ip("192.0.2.12")).unwrap();
        assert!(range.contains(ip("192.0.2.10")));
        assert!(range.contains(ip("192.0.2.12")));
        assert!(!range.contains(ip("192.0.2.13")));
        assert!(range.contains(ip("::ffff:192.0.2.11")));
        assert_eq!(
            range.addresses().collect::<Vec<_>>(),
            [ip("192.0.2.10"), ip("192.0.2.11"), ip("192.0.2.12")]
        );
    }

    #[test]
    fn a_range_counts_across_an_octet_and_in_either_family() {
        let v4 = AddressRange::new(ip("192.0.2.255"), ip("192.0.3.0")).unwrap();
        assert_eq!(v4.addresses().count(), 2);
        let v6 = AddressRange::new(ip("2001:db8::ffff"), ip("2001:db8::1:0")).unwrap();
        assert_eq!(
            v6.addresses().collect::<Vec<_>>(),
            [ip("2001:db8::ffff"), ip("2001:db8::1:0")]
        );
    }

    #[test]
    fn a_range_counts_its_size_up_to_the_whole_space() {
        let v4 = AddressRange::new(ip("10.0.0.0"), ip("10.0.255.255")).unwrap();
        assert_eq!(v4.size(), 65_536);
        let one = AddressRange::new(ip("192.0.2.1"), ip("192.0.2.1")).unwrap();
        assert_eq!(one.size(), 1);
        let all =
            AddressRange::new(ip("::"), ip("ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff")).unwrap();
        assert_eq!(all.size(), u128::MAX);
    }

    #[test]
    fn a_range_in_ipv4_mapped_form_holds_its_ipv4_addresses() {
        let range = AddressRange::new(ip("::ffff:192.0.2.10"), ip("::ffff:192.0.2.12")).unwrap();
        assert_eq!(range.first(), ip("192.0.2.10"));
        assert_eq!(range.last(), ip("192.0.2.12"));
        assert!(range.contains(ip("192.0.2.11")));
        assert!(range.contains(ip("::ffff:192.0.2.11")));
    }

    #[test]
    fn a_range_that_runs_into_the_ipv4_mapped_block_is_none() {
        assert_eq!(
            AddressRange::new(ip("::fffe:ffff:ffff"), ip("::ffff:0.0.0.5")),
            None
        );
    }

    #[test]
    fn a_range_of_mixed_families_or_backwards_is_none() {
        assert_eq!(AddressRange::new(ip("192.0.2.1"), ip("2001:db8::1")), None);
        assert_eq!(AddressRange::new(ip("192.0.2.2"), ip("192.0.2.1")), None);
    }
}
