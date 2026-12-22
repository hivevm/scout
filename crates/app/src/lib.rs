//! Wires the core with its domain modules and adapters. The only crate that names both.

use std::sync::Arc;

use adapter_memory::MemoryRepository;
use core_app::Core;
use mod_inventory::Inventory;

/// A core on a repository in memory, with every domain module.
#[must_use]
pub fn in_memory() -> Core {
    Core::new(Arc::new(MemoryRepository::new()), vec![Box::new(Inventory)])
}
