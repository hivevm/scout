//! The repository port, held by the memory adapter through the shared contract of `core-app`.

use adapter_memory::MemoryRepository;

// Verifies: API-subject-data-ends-after-absence
// The memory adapter keeps nothing beyond its process and has no pruning, so it runs no case of
// pruning.
core_app::repository_contract!(Box::new(MemoryRepository::new()));

mod tokens {
    use adapter_memory::MemoryRepository;

    core_app::tokens_contract!(Box::new(MemoryRepository::new()));
}

mod credentials {
    use adapter_memory::MemoryRepository;

    // Verifies: SEC-credentials-sealed-in-sqlite
    core_app::credentials_contract!(MemoryRepository::new());
}

mod clock {
    use adapter_memory::MemoryRepository;

    // Verifies: ARC-moves-kept-by-the-topology G-7
    core_app::clock_contract!(|clock| Box::new(MemoryRepository::with_clock(clock)));
}
