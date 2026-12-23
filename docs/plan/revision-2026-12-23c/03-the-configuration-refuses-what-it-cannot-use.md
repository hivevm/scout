# Ticket: The configuration file refuses a setting named twice and a zero it cannot use

<!-- Filed by the design revision of 2026-12-23 (3). A fallback no decision asked for. Evidence:
     finding 11 of the review of ticket 10 of snmp-discovery (#31), left under its *Doubts*. -->

## What to build

`ServeConfig::parse` in `crates/app/src/serve.rs` reads `name = value` lines into a map:

- a setting named twice keeps its last value, and nothing says so;
- `snmp_timeout_ms = 0`, `snmp_port = 0`, and `snmp_retries = 0` are taken as given, while the two
  rates refuse zero;
- `retention_days = 0` is taken as given, so `App::prune` would delete every change not in force;
- a `retention_days` too large saturates instead of being refused.

The file refuses each of these by the name of the setting and why, before anything opens, as it
refuses a wrong or missing setting today. What `retention_days = 0` means is the maintainer's
(`.scratch/revision-questions.md`, question 3); the criterion below follows his answer.

## Acceptance criteria

- [ ] Given a configuration that names a setting twice, when `scout serve` starts, then it refuses
      with the name of the setting, and opens neither the database nor the collector.
- [ ] Given `snmp_timeout_ms = 0` or `snmp_port = 0`, when `scout serve` starts, then it refuses
      with the name of the setting and that it must not be zero.
- [ ] Given `retention_days = 0`, when `scout serve` starts, then it does what question 3 decided.
- [ ] Given `a_configuration_with_a_wrong_or_missing_setting_is_refused_by_name`, when it runs,
      then it passes unchanged.

## Read first

- Touches: `crates/app/src/serve.rs`, `crates/app/tests/serve.rs`
- ADRs: API-rest-on-axum-with-tokens (the wiring of the server in `crates/app/`).
- Conventions: "A fallback stands only with the test that reaches it".

## Blocked by

- None (can start immediately)

## Mode

with the human until question 3 is answered; then unattended. The stop: the session hands off
where a criterion asks to change how `serve` opens the key file or the keyring.
