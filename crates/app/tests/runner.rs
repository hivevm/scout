//! The steps of a run through the core's runner, with a planner that records what it is asked
//! with: the bound of the hop limit, and what a finished run keeps.

use std::sync::{Arc, Mutex};

use adapter_memory::MemoryRepository;
use adapter_secrets_file::FileSealer;
use core_app::{
    Core, Gate, HOP_LIMIT_BOUND, Keyring, PlanInput, Planner, Repository, Runner, ScanDispatch,
    TargetFailure,
};
use core_model::{
    AddressRange, Batch, Credential, Identifier, Job, Kind, Observation, Scope, Source, kinds,
};
use tempfile::TempDir;

/// What the planner was asked with, each time.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Asked {
    hop_limit: u32,
    start: usize,
    observations: usize,
    dispatched: usize,
}

/// A planner that records what it is asked with and yields the target `192.0.2.1` once.
#[derive(Default)]
struct Recording {
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl Planner for Recording {
    fn targets(&self, input: &PlanInput<'_>) -> Vec<Job> {
        let mut asked = self.asked.lock().unwrap();
        asked.push(Asked {
            hop_limit: input.scope.hop_limit,
            start: input.start.len(),
            observations: input.observations.len(),
            dispatched: input.dispatched.len(),
        });
        if input.dispatched.is_empty() && !input.start.is_empty() {
            vec![Job {
                run: input.run.into(),
                scope: input.scope.name.to_string(),
                target: "192.0.2.1".into(),
                hop: 0,
            }]
        } else {
            Vec::new()
        }
    }

    fn failures(&self, _batch: &Batch) -> Vec<TargetFailure> {
        Vec::new()
    }
}

/// A collector whose every target reports one neighbour.
struct Neighbourly;

impl ScanDispatch for Neighbourly {
    fn dispatch(&self, job: &Job, _credentials: &[Credential]) -> Batch {
        Batch {
            observations: vec![Observation {
                id: format!("{}/{}/neighbor", job.run, job.target),
                source: Some(Source {
                    collector: "c1".into(),
                    adapter: "test".into(),
                    run: job.run.clone(),
                }),
                observed_at_ms: 1_000,
                scope: job.scope.clone(),
                subject: vec![Identifier::of("address", &job.target)],
                kind: Some(Kind::of(kinds::NEIGHBOR.0, kinds::NEIGHBOR.1)),
                complete: true,
                payload: Vec::new(),
            }],
        }
    }

    fn discard(&self) {}
}

/// A runner on a repository in memory that holds the scope `lab` of the hop limit, and what its
/// planner is asked with. The scope is stored through the repository, as one stored before the
/// core refused a hop limit over its bound.
fn runner(hop_limit: u32) -> (Runner, Arc<Mutex<Vec<Asked>>>, TempDir) {
    let dir = TempDir::new().unwrap();
    let key = dir.path().join("scout.key");
    adapter_secrets_file::create_key(&key).unwrap();
    let repository = Arc::new(MemoryRepository::new());
    let core = Arc::new(Core::new(repository.clone(), Vec::new()));
    Repository::define_scope(
        &*repository,
        &Scope {
            name: core_model::Name::new("lab").unwrap(),
            ranges: vec![
                AddressRange::new("192.0.2.1".parse().unwrap(), "192.0.2.1".parse().unwrap())
                    .unwrap(),
            ],
            exclusions: Vec::new(),
            hop_limit,
        },
    )
    .unwrap();
    let gate = Arc::new(Gate::new(Arc::new(Neighbourly)));
    let keyring = Keyring::open(
        repository.clone(),
        Arc::new(FileSealer::open(&key).unwrap()),
        Some(gate.clone()),
    )
    .unwrap();
    let planner = Recording::default();
    let asked = planner.asked.clone();
    let runner = Runner::new(repository, core, Arc::new(keyring), gate, Box::new(planner));
    (runner, asked, dir)
}

#[test]
fn a_hop_limit_stored_over_the_bound_plans_with_the_bound() {
    for (given, planned) in [
        (HOP_LIMIT_BOUND + 1, HOP_LIMIT_BOUND),
        (HOP_LIMIT_BOUND, HOP_LIMIT_BOUND),
    ] {
        let (runner, asked, _dir) = runner(given);
        runner.begin("r1", "lab", None).unwrap();
        let _ = runner.next("r1");

        assert_eq!(
            asked.lock().unwrap()[0].hop_limit,
            planned,
            "a scope of {given}"
        );
    }
    assert_eq!(HOP_LIMIT_BOUND, 16);
}

#[test]
fn a_finished_run_answers_its_status_and_keeps_nothing_it_planned_from() {
    let (runner, asked, _dir) = runner(1);
    runner.begin("r1", "lab", None).unwrap();
    for job in runner.next("r1") {
        runner.run_job(&job);
    }
    assert!(runner.next("r1").is_empty());
    assert_eq!(
        asked.lock().unwrap().last(),
        Some(&Asked {
            hop_limit: 1,
            start: 1,
            observations: 1,
            dispatched: 1,
        }),
        "the run planned from its start, its report, and its job"
    );

    runner.finish("r1");

    let status = runner.status("r1").unwrap();
    assert!(status.completed);
    assert_eq!(status.done, ["192.0.2.1"]);
    assert!(status.open.is_empty() && status.failed.is_empty());
    assert!(runner.next("r1").is_empty());
    assert_eq!(
        asked.lock().unwrap().last(),
        Some(&Asked {
            hop_limit: 1,
            start: 0,
            observations: 0,
            dispatched: 0,
        }),
        "a finished run keeps no start, report, or job"
    );
}

#[test]
fn the_gate_dispatches_through_to_its_collector() {
    let job = Job {
        run: "r1".into(),
        scope: "lab".into(),
        target: "192.0.2.1".into(),
        hop: 0,
    };

    let batch = Gate::new(Arc::new(Neighbourly)).dispatch(&job, &[]);

    assert_eq!(batch, Neighbourly.dispatch(&job, &[]));
}
