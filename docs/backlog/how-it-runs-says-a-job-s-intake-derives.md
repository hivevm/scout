# *How it runs* says the intake of a run's job derives

**Observed:** The paragraph on a run in the section *How it runs* of `docs/ARCHITECTURE.md`
says that `Runner::run_job` "submits what came back to the intake, which stores it and
derives the inventory and the topology". Since API-derive-per-wave, the batch of a run's job
is stored alone ([API-derive-per-wave §16](../adr/API-derive-per-wave.md)), and the run derives
its scope once at the end of each wave, in `Runner::next`
([API-derive-per-wave §17](../adr/API-derive-per-wave.md)). The sentence predates that ADR. The
session of ticket 03 of the revision of 2026-12-25 edited the sentence after it and left this
one, as outside its ticket.

**Where:** `docs/ARCHITECTURE.md`, the section *How it runs*, the paragraph that starts
"A run starts at".
