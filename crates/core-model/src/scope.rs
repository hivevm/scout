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
/// an IPv4-mapped address counts as its IPv4 address. So a range never holds the IPv4-mapped block
/// `::ffff:0:0/96`, and a range of IPv6 that spans it holds none of the block's addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AddressRange {
    first: IpAddr,
    last: IpAddr,
}

impl AddressRange {
    /// The range from `first` to `last` in their canonical form, or `None` if in that form they
    /// differ in family or `last` lies before `first`. A range of IPv6 with one end in the
    /// IPv4-mapped block is `None` by that rule, as [`Self::touches_the_mapped_block`] tells.
    #[must_use]
    pub fn new(first: IpAddr, last: IpAddr) -> Option<Self> {
        let (first, last) = (first.to_canonical(), last.to_canonical());
        (first.is_ipv4() == last.is_ipv4() && first <= last).then_some(Self { first, last })
    }

    /// Whether `first` and `last`, as written, are both IPv6 and exactly one of them lies in the
    /// IPv4-mapped block, so that the range of them is `None`.
    #[must_use]
    pub fn touches_the_mapped_block(first: IpAddr, last: IpAddr) -> bool {
        match (first, last) {
            (IpAddr::V6(first), IpAddr::V6(last)) => {
                first.to_ipv4_mapped().is_some() != last.to_ipv4_mapped().is_some()
            }
            _ => false,
        }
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

    /// How many addresses it holds, as many as [`Self::addresses`] yields: a range of IPv6 that
    /// spans the IPv4-mapped block counts none of the block's 2^32 addresses.
    #[must_use]
    pub fn size(&self) -> u128 {
        // The whole space of IPv6 spans the block, so neither branch overflows.
        let span = bits(self.last) - bits(self.first);
        if self.spans_the_mapped_block() {
            span - (MAPPED_LAST - MAPPED_FIRST)
        } else {
            span + 1
        }
    }

    /// Whether it holds the address, read in its canonical form.
    #[must_use]
    pub fn contains(&self, address: IpAddr) -> bool {
        let address = address.to_canonical();
        address.is_ipv4() == self.first.is_ipv4() && self.first <= address && address <= self.last
    }

    /// Its addresses in ascending order. A range of IPv6 that spans the IPv4-mapped block jumps
    /// from `::fffe:ffff:ffff` to `::1:0:0:0` and walks none of the block's addresses.
    pub fn addresses(&self) -> impl Iterator<Item = IpAddr> + use<> {
        let v4 = self.first.is_ipv4();
        let (first, last) = (bits(self.first), bits(self.last));
        let (below, above) = if self.spans_the_mapped_block() {
            (first..=MAPPED_FIRST - 1, Some(MAPPED_LAST + 1..=last))
        } else {
            (first..=last, None)
        };
        below.chain(above.into_iter().flatten()).map(move |n| {
            if v4 {
                IpAddr::V4(Ipv4Addr::from_bits(u32::try_from(n).unwrap_or(u32::MAX)))
            } else {
                IpAddr::V6(Ipv6Addr::from_bits(n))
            }
        })
    }

    /// Whether it is a range of IPv6 with the IPv4-mapped block between its ends. Its ends never
    /// lie in the block, as each is in its canonical form.
    fn spans_the_mapped_block(&self) -> bool {
        self.first.is_ipv6() && bits(self.first) < MAPPED_FIRST && MAPPED_LAST < bits(self.last)
    }
}

/// The first and the last address of the IPv4-mapped block `::ffff:0:0/96`.
const MAPPED_FIRST: u128 = 0xffff_0000_0000;
const MAPPED_LAST: u128 = 0xffff_ffff_ffff;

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
        assert_eq!(all.size(), u128::MAX - 0xffff_ffff);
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
    fn a_range_across_the_ipv4_mapped_block_skips_it() {
        let range = AddressRange::new(ip("::fffe:ffff:ffff"), ip("::1:0:0:1")).unwrap();
        assert_eq!(
            range.addresses().take(4).collect::<Vec<_>>(),
            [ip("::fffe:ffff:ffff"), ip("::1:0:0:0"), ip("::1:0:0:1")]
        );
        assert_eq!(range.size(), 3);
        assert!(!range.contains(ip("192.0.2.20")));
        assert!(!range.contains(ip("::ffff:192.0.2.20")));
    }

    #[test]
    fn the_whole_ipv6_space_holds_no_ipv4_address() {
        let all =
            AddressRange::new(ip("::"), ip("ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff")).unwrap();
        assert!(all.contains(ip("2001:db8::1")));
        assert!(!all.contains(ip("192.0.2.20")));
        assert_eq!(all.size(), u128::MAX - 0xffff_ffff);
    }

    #[test]
    fn a_range_of_mixed_families_or_backwards_is_none() {
        assert_eq!(AddressRange::new(ip("192.0.2.1"), ip("2001:db8::1")), None);
        assert_eq!(AddressRange::new(ip("192.0.2.2"), ip("192.0.2.1")), None);
    }
}
