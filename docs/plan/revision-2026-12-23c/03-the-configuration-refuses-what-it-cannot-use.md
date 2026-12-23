# Ticket: The configuration file refuses a setting named twice and a zero it cannot use

<!-- Filed by the design revision of 2026-12-23 (3). A fallback no decision asked for. Evidence:
     finding 11 of the review of ticket 10 of snmp-discovery (#31), left under its *Doubts*. -->

## What to build

`ServeConfig::parse` in `crates/app/src/serve.rs` reads `name = value` lines into a map:

- a setting named twice keeps its last value, and nothing says so;
- `snmp_timeout_ms = 0` and `snmp_port = 0` are taken as given, while the two rates refuse zero;
  `snmp_retries = 0` stays allowed, one attempt without a repeat;
- `retention_days = 0` is taken as given, so `App::prune` would delete every change not in force;
- a `retention_days` whose seconds overflow saturates instead of being refused.

The file refuses each of these by the name of the setting and why, before anything opens, as it
refuses a wrong or missing setting today. The maintainer decided on 2026-12-23 that a retention of
zero is refused, likelier a typo than a wish to keep no history.

## Acceptance criteria

- [ ] Given a configuration that names a setting twice, when `scout serve` starts, then it refuses
      with the name of the setting, and opens neither the database nor the collector.
- [ ] Given `snmp_timeout_ms = 0` or `snmp_port = 0`, when `scout serve` starts, then it refuses
      with the name of the setting and that it must not be zero.
- [ ] Given `retention_days = 0`, when `scout serve` starts, then it refuses with the name
      `retention_days` and that it must not be zero, and opens neither the database nor the
      collector.
- [ ] Given `retention_days = 18446744073709551615`, when `scout serve` starts, then it refuses
      with the name `retention_days`; given `snmp_retries = 0`, then it starts.
- [ ] Given `a_configuration_with_a_wrong_or_missing_setting_is_refused_by_name`, when it runs,
      then it passes unchanged.

## Read first

- Touches: `crates/app/src/serve.rs`, `crates/app/tests/serve.rs`
- ADRs: API-rest-on-axum-with-tokens (the wiring of the server in `crates/app/`).
- Conventions: "A fallback stands only with the test that reaches it".

## Blocked by

- None (can start immediately)

## Mode

unattended. The maintainer answered question 3 on 2026-12-23. The conditions of
NUC-large-work-is-planned §10:

- Tests decide the criteria: new cases in `crates/app/tests/serve.rs`, and
  `a_configuration_with_a_wrong_or_missing_setting_is_refused_by_name` unchanged.
- The scope is isolated: `ServeConfig::parse` and its tests. A wrong result costs one revert of
  the pull request.
- It touches no function that DEV-agent-harness-of-three clause 11 keeps with the maintainer:
  `parse` reads the path of the key file and opens nothing. From its claim it counts as one of the
  three open tickets of clause 9.
- A wrong result shows as a test that fails or as a valid configuration refused. A revert undoes
  it. `scripts/check-all.sh` green with the new cases proves it right.
- The stop: the session leaves its state here and hands off when a criterion asks to change how
  `serve` opens the key file, the keyring, or the collector, or after two attempts at a criterion
  that fail.
