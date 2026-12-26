# SEC-action-references: The workflows reference the actions of GitHub and of hivevm by their major version tag, raised by Dependabot

- **Status:** ⚪ superseded by SEC-action-references-by-nuc-sense
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `.github/workflows/`, `.github/dependabot.yml`, `scripts/host/github/check-action-refs.sh`

## Context

The workflows the template ships run actions of two owners, referenced by their major version
tag: GitHub's own, such as `actions/checkout`, and `hivevm/nuc-tools`, which installs `nuc` and
comes from the organization that owns this repository. `.github/dependabot.yml` raises a new
major by a pull request. [OPS-rust-toolchain](OPS-rust-toolchain.md) and
[OPS-dev-container](OPS-dev-container.md) add toolchain steps to the one CI job, and the
maintainer chose `actions/cache` for its cache, an action of GitHub's too. No action of another
owner is planned.

The [catalogue entry](../../.agents/skills/propose-adr/concepts/action-references.md) offers the
major version tag for first-party actions and few maintainers, and the full commit SHA for
third-party actions, a release pipeline, or a token with write access. A tag is mutable: whoever
controls the action's repository can repoint it. For `actions/*`, that is GitHub, which runs the
workflow anyway. For `hivevm/*`, that is the organization that owns this repository.

The CI job holds no secret of the system. Q-1 protects the device credentials, which never reach
CI. The maintainer chose the major version tag with Dependabot.

## Decision

We will reference every action of the workflows by its major version tag and let Dependabot raise
it.

1. Every `uses:` line of a workflow must reference an action as `owner/action@vN`.
2. `.github/dependabot.yml` must keep its `github-actions` entry.
3. An action whose owner is neither `actions` nor `hivevm` must not join a workflow without an ADR
   that decides its reference.

**Out of scope:**

- A release pipeline, which would hold a token with write access. Its ADR decides its own
  references.
- The Dev Container Features, which
  [NUC-container-hides-host-daemon](NUC-container-hides-host-daemon.md) locks.

## Latitude

None.

## Alternatives considered

- **Full commit SHA with a version comment** — every change of the code that runs is a reviewed
  diff. For actions of GitHub's own, the gain is small, and Dependabot opens a pull request for
  every patch.
- **A full version tag such as `@v4.2.1`** — as mutable as the major tag and as frozen as a SHA.

## Sources / Prior art

- The catalogue entry for
  [action references](../../.agents/skills/propose-adr/concepts/action-references.md),
  which cites the compromise of `tj-actions/changed-files`.
- GitHub, *Security hardening for GitHub Actions* —
  <https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions#using-third-party-actions>.

## Consequences

- Positive: fixes within a major arrive without a pull request.
- Positive: one form across the workflows, held by a check.
- Negative / trade-offs: a repointed tag of `actions/*` runs before anyone sees a diff. The
  project accepts that for GitHub's own actions.
- Follow-ups: an action of another owner, should one become necessary, comes with an ADR of its
  own.

## Enforcement

- The check `scripts/host/github/check-action-refs.sh` runs
  `scripts/host/github/sensor-action-refs.sh --require major-tag`. It fails on every `uses:` line
  outside the major tag form and on a missing `github-actions` entry in
  `.github/dependabot.yml`. It also fails on an action whose owner is neither `actions` nor
  `hivevm`. Its self-test cites this ADR with `Verifies: SEC-action-references`.
- `scripts/check-all.sh` finds the check among the GitHub adapter's scripts and runs it on every
  push.
