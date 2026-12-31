//! The types generated from the Protobuf files under `schema/`, one module per package.

#![allow(clippy::all)]

/// The envelope of every observation.
pub mod envelope {
    /// Version 1 of the envelope.
    pub mod v1 {
        include!(concat!(env!("OUT_DIR"), "/scout.envelope.v1.rs"));
    }
}

/// The payloads of the observation kinds of discovery.
pub mod discovery {
    /// `discovery.reachable`: an address answered.
    pub mod reachable {
        /// Version 1.
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/scout.discovery.reachable.v1.rs"));
        }
    }
}

/// The payloads of the observation kinds of the inventory.
pub mod inventory {
    /// `inventory.system`: what a device answers about itself as a whole.
    pub mod system {
        /// Version 1.
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/scout.inventory.system.v1.rs"));
        }
    }
    /// `inventory.component`: one physical part of a device.
    pub mod component {
        /// Version 1.
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/scout.inventory.component.v1.rs"));
        }
    }
    /// `inventory.interface`: one interface of a device.
    pub mod interface {
        /// Version 1.
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/scout.inventory.interface.v1.rs"));
        }
    }
    /// `inventory.bridge-port`: one bridge port of a device.
    pub mod bridge_port {
        /// Version 1.
        pub mod v1 {
            include!(concat!(
                env!("OUT_DIR"),
                "/scout.inventory.bridge_port.v1.rs"
            ));
        }
    }
    /// `inventory.aggregate-port`: one port of a device and the aggregate it is attached to.
    pub mod aggregate_port {
        /// Version 1.
        pub mod v1 {
            include!(concat!(
                env!("OUT_DIR"),
                "/scout.inventory.aggregate_port.v1.rs"
            ));
        }
    }
    /// `inventory.spanning-tree`: the spanning tree of a device.
    pub mod spanning_tree {
        /// Version 1.
        pub mod v1 {
            include!(concat!(
                env!("OUT_DIR"),
                "/scout.inventory.spanning_tree.v1.rs"
            ));
        }
    }
    /// `inventory.vlan`: one VLAN of a device.
    pub mod vlan {
        /// Version 1.
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/scout.inventory.vlan.v1.rs"));
        }
    }
    /// `inventory.correction`: a merge or a split of devices set by hand.
    pub mod correction {
        /// Version 1.
        pub mod v1 {
            include!(concat!(
                env!("OUT_DIR"),
                "/scout.inventory.correction.v1.rs"
            ));
        }
    }
}

/// The payloads of the observation kinds of the network layer.
pub mod net {
    /// `net.address`: an IP address a device holds, with its interface.
    pub mod address {
        /// Version 1.
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/scout.net.address.v1.rs"));
        }
    }
    /// `net.resolution`: one entry of a device's resolution table.
    pub mod resolution {
        /// Version 1.
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/scout.net.resolution.v1.rs"));
        }
    }
}

/// The payloads of the observation kinds of the topology.
pub mod topology {
    /// `topology.neighbor`: one neighbour a device reports.
    pub mod neighbor {
        /// Version 1.
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/scout.topology.neighbor.v1.rs"));
        }
    }
    /// `topology.forwarding`: one entry of a device's forwarding table.
    pub mod forwarding {
        /// Version 1.
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/scout.topology.forwarding.v1.rs"));
        }
    }
    /// `topology.correction`: a link set by hand.
    pub mod correction {
        /// Version 1.
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/scout.topology.correction.v1.rs"));
        }
    }
}

/// The payloads of the observation kinds of collection.
pub mod collect {
    /// `collect.failure`: one failure of a query's failure list.
    pub mod failure {
        /// Version 1.
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/scout.collect.failure.v1.rs"));
        }
    }
}

/// The job: the order to one collector to query one target in a run.
pub mod job {
    /// Version 1.
    pub mod v1 {
        include!(concat!(env!("OUT_DIR"), "/scout.job.v1.rs"));
    }
}
