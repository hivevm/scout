# Architecture — <Project Name>

> The system **as it stands today**: the parts it is built from, what each is responsible for, and
> how they fit together. It holds no rule and no decision. It names the ADR behind each structural
> choice; where it disagrees with an accepted ADR, the ADR is right and this document is stale. It
> is updated in the same change as the structure it describes
> ([NUC-documents-are-fixed](adr/NUC-documents-are-fixed.md)).
>
> **Last design revision:** 2026-12-20, due after 50 changes. The number is this project's to set
> ([NUC-design-is-revised §4](adr/NUC-design-is-revised.md)).

## Context

What sits outside the system and what crosses its boundary. A diagram earns its place here more
than anywhere else, and none beats one that has stopped being true.

The host crosses the boundary through its adapter alone: what the host reads and the scripts
that call it, on GitHub `.github/` and `scripts/host/github/`. The core of the template, its
scripts and their library, the git hooks, and the scripts of the skills, needs git and bash alone
([NUC-host-is-an-adapter](adr/NUC-host-is-an-adapter.md)). Its hooks hand their work to `nuc`
where it is installed ([NUC-hooks-run-nuc](adr/NUC-hooks-run-nuc.md)).

TODO — fill in once the system has a boundary worth drawing.

## Building blocks

The parts the system is made of, each with one responsibility, named in the vocabulary of
[`GLOSSARY.md`](GLOSSARY.md). One level deep, deeper only where the size of a part earns it. The
golden path and the test pattern an agent copies from are named here.

- **<Part>** — what it is responsible for, what it deliberately does not do, and the ADR that
  put it there.

TODO — fill in once there is more than one part.

## How it runs

The few paths worth following end to end, such as a request, a job, or a build, and where state
lives between them. Only what a newcomer would otherwise reconstruct from code.

TODO — fill in once there is more than one part to connect.
