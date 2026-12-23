# An observation's scope is not checked at the intake

**Observed:** `Core::submit` takes an observation in any scope. It holds the scope neither to the
rule of a scope's name (`core_app::is_valid_name`: 1 to 64 letters, digits, `.`, `_`, `-`) nor to
a defined scope. The REST adapter checks a correction's scope against both itself, with 400 and
422; the observations of a collector take the same port unchecked. A device identifier holds its
scope before a `/`, so a scope such as `a/b` would make identifiers that read two ways. Whether the
intake port holds every observation to both rules is a decision about the port. The
maintainer moved it to the backlog on 2026-12-23 (review of ticket 06, round 2, problem C), and
decided the same day that it becomes a ticket once ticket 03 of `revision-2026-12-23b` (names as
types) lands.

**Where:** `validate` and `ObservationIntake for Core` in `crates/core-app/src/core.rs`; the check
of a correction's scope in `correct` of `crates/adapter-rest/src/routes.rs`, which the rule of the
port would replace.
