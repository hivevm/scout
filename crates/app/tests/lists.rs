//! Complete lists through the observation intake, on the core in memory and on a SQLite file: the
//! repository stores a complete list whole where it differs from the last one of its key, and the
//! inventory lists what the last complete list names.

mod common;

use app::{App, Config};
use core_app::{DeviceFilter, Inquiry, ObservationIntake, Page, ScopeDefinition};
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::system::v1::System;
use core_model::{Batch, Device, Identifier, Kind, Name, Observation, Scope, Source, kinds};
use prost::Message;
use tempfile::TempDir;

fn observation(id: &str, run: &str, kind: (&str, u32), payload: Vec<u8>) -> Observation {
    Observation {
        id: id.into(),
        source: Some(Source {
            collector: "c1".into(),
            adapter: "test".into(),
            run: run.into(),
        }),
        observed_at_ms: 1_766_400_000_000,
        scope: "lab".into(),
        subject: vec![
            Identifier::of("address", "192.0.2.10"),
            Identifier::of("engine-id", "e1"),
        ],
        kind: Some(Kind::of(kind.0, kind.1)),
        complete: true,
        payload,
    }
}

/// The batch of one run: the system, and the complete list of components that names `modules`,
/// one observation of an empty payload where it names none.
fn run(run: &str, modules: &[&str]) -> Batch {
    let system = System {
        object_id: "1.3.6.1.4.1.890.1.15".into(),
        ..System::default()
    };
    let mut observations = vec![observation(
        &format!("{run}/system"),
        run,
        kinds::SYSTEM,
        system.encode_to_vec(),
    )];
    for module in modules {
        let component = Component {
            name: (*module).into(),
            class: "module".into(),
            ..Component::default()
        };
        let id = format!("{run}/{module}");
        observations.push(observation(
            &id,
            run,
            kinds::COMPONENT,
            component.encode_to_vec(),
        ));
    }
    if modules.is_empty() {
        let id = format!("{run}/none");
        observations.push(observation(&id, run, kinds::COMPONENT, Vec::new()));
    }
    Batch { observations }
}

fn components<C: Inquiry>(core: &C) -> Vec<String> {
    let devices: Vec<Device> = core
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap()
        .items;
    assert_eq!(devices.len(), 1, "{devices:#?}");
    devices[0]
        .components
        .iter()
        .map(|c| c.name.clone())
        .collect()
}

/// The runs of the criteria in turn on one core.
fn lists_follow_the_last_complete_list<C: Inquiry + ObservationIntake + ScopeDefinition>(core: &C) {
    core.define_scope(&Scope::named(Name::new("lab").unwrap()))
        .unwrap();
    let first = core.submit(run("r1", &["X", "M"])).unwrap();
    assert_eq!(first.stored.len(), 3);
    assert_eq!(components(core), ["M", "X"]);

    let shorter = core.submit(run("r2", &["M"])).unwrap();
    assert_eq!(shorter.stored, ["r2/M"]);
    assert_eq!(components(core), ["M"]);

    let same = core.submit(run("r3", &["M"])).unwrap();
    assert!(same.stored.is_empty(), "{same:?}");
    assert_eq!(components(core), ["M"]);

    let empty = core.submit(run("r4", &[])).unwrap();
    assert_eq!(empty.stored, ["r4/none"]);
    assert!(components(core).is_empty());
}

// Verifies: G-17
#[test]
fn in_memory_the_inventory_lists_what_the_last_complete_list_names() {
    lists_follow_the_last_complete_list(&app::in_memory());
}

// Verifies: G-17 API-subject-data-ends-after-absence
#[test]
fn on_sqlite_the_inventory_lists_what_the_last_complete_list_names() {
    let dir = TempDir::new().unwrap();
    let app = App::open(&config(&dir), common::idle()).unwrap();
    lists_follow_the_last_complete_list(app.core());
}

/// The configuration of the database `scout.db` in the directory, and of a key file beside it,
/// made where none is.
fn config(dir: &TempDir) -> Config {
    let key = dir.path().join("scout.key");
    if !key.exists() {
        app::create_key(&key).unwrap();
    }
    Config::new(dir.path().join("scout.db"), key)
}
