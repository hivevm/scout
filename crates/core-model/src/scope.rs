use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// A named part of the network that discovery may query: its allowed ranges, its exclusions, and
/// how many neighbour steps a run follows from its starting addresses.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scope {
    /// Its name.
    pub name: String,
    /// The ranges a target must lie in.
    pub ranges: Vec<AddressRange>,
    /// The ranges no target may lie in; they win over `ranges`.
    pub exclusions: Vec<AddressRange>,
    /// How many neighbour steps a run follows from its starting addresses; 0 follows none.
    pub hop_limit: u32,
}

/// The addresses of one family from a first to a last, both included.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AddressRange {
    first: IpAddr,
    last: IpAddr,
}

impl AddressRange {
    /// The range from `first` to `last`, or `None` if they differ in family or `last` lies before
    /// `first`.
    #[must_use]
    pub fn new(first: IpAddr, last: IpAddr) -> Option<Self> {
        (first.is_ipv4() == last.is_ipv4() && first <= last).then_some(Self { first, last })
    }

    /// The range of one address.
    #[must_use]
    pub fn single(address: IpAddr) -> Self {
        Self {
            first: address,
            last: address,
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

    /// Whether it holds the address.
    #[must_use]
    pub fn contains(&self, address: IpAddr) -> bool {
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
        assert!(!range.contains(ip("::ffff:192.0.2.11")));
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
    fn a_range_of_mixed_families_or_backwards_is_none() {
        assert_eq!(AddressRange::new(ip("192.0.2.1"), ip("2001:db8::1")), None);
        assert_eq!(AddressRange::new(ip("192.0.2.2"), ip("192.0.2.1")), None);
    }
}
