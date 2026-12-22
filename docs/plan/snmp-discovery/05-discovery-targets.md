# Ticket: Targets of a run from scopes, exclusions, neighbours, and the hop limit

## What to build

`mod-discovery` decides the targets of a run. It takes the allowed ranges and exclusions of a
scope, and the neighbour reports of the run so far, and yields the jobs to dispatch: each address
of the ranges not excluded, and each neighbour whose management address lies in an allowed range,
once per run, within the hop limit. A neighbour outside the ranges is recorded but yields no job.

## Acceptance criteria

- [ ] D1: Given a range with an exclusion, then no job ever names the excluded address.
- [ ] D2: Given a neighbour whose address lies outside every range, then it is recorded and no job
      names it.
- [ ] D3: Given a `collect.failure/1` for wrong credentials, then the device stays and no job is
      repeated in the same run.
- [ ] D4: Given two devices reporting the same new neighbour, then there is one job for it in the
      run.
- [ ] Given a hop limit of 1, when a neighbour of a neighbour lies in the ranges, then no job names
      it.
- [ ] Given an exclusion that overlaps an allowed range in part, then only the addresses outside
      the exclusion are targets.

## Read first

- Touches: `crates/mod-discovery/`, `crates/core-model/`
- Glossary: Scope, Run, Job, Target, Hop limit.
- The golden path in `docs/ARCHITECTURE.md`; the spec's section *Discovery*.
- Seam: the deriver of the domain module, fed with a scope and generated observations.

## Blocked by

- docs/plan/snmp-discovery/01-golden-path.md

## Mode

unattended —
- a test decides each criterion;
- the scope is one domain module, and a wrong result costs one revert;
- it touches no credential code and fits under the cap of two;
- a wrong target shows in the cases D1–D4, which prove it right;
- stop: past three failing attempts at one criterion, the session writes its state here and hands
  off.
