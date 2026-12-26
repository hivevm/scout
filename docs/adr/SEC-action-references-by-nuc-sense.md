# SEC-action-references-by-nuc-sense: The workflows reference the actions of GitHub and of hivevm by their major version tag, raised by Dependabot, and a check holds it through nuc's sensor

- **Status:** 🟢 accepted
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `.github/workflows/`, `.github/dependabot.yml`, `.github/scripts/check-action-refs.sh`, `nuc.toml`
- **Supersedes:** [SEC-action-references](SEC-action-references.md)

## Context

This ADR carries over every clause of [SEC-action-references](SEC-action-references.md). Clauses
1 to 3 keep their numbers and their words. It changes only what the runner of v0.14.3 decided and
the paths that move with the take-up of template v0.16.0:

- The check moves to `.github/scripts/check-action-refs.sh`, the host's adapter of v0.16.0, and
  keeps the check of the owners alone.
- A `[[check]]` table of `nuc.toml` runs `nuc sense action-refs --require major-tag`, in place of
  the template's sensor script, which the take-up removes. The check does not call it: a script
  under `.github/scripts/` needs nothing beyond the tools of
  [NUC-checks-run-by-nuc §6](NUC-checks-run-by-nuc.md).
- A `[[check]]` table of `nuc.toml` runs the check, and another its self-test, in place of the
  runner's discovery.

Template v0.15.0 removed the runner, and this project takes up v0.16.0 from v0.14.3.
`nuc` runs the template's checks and sensors from the list it carries, and a project declares its
own checks as `[[check]]` tables of `nuc.toml`.

The workflows the template ships run actions of two owners, referenced by their major version
tag: GitHub's own, such as `actions/checkout`, and `hivevm/nuc-tools`, which installs `nuc` and
comes from the organization that owns this repository. `.github/dependabot.yml` raises a new
major by a pull request. [OPS-rust-toolchain-gated-by-nuc](OPS-rust-toolchain-gated-by-nuc.md)
and [OPS-dev-container-with-nuc](OPS-dev-container-with-nuc.md) add toolchain steps to the one CI
job, and the maintainer chose `actions/cache` for its cache, an action of GitHub's too. No action
of another owner is planned.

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
- The sensor `action-refs` of nuc 0.13.0, run on 2026-12-26 with `--require major-tag` on the
  workflows of this repository and on a copy without `.github/dependabot.yml`. It passes on the
  first and fails on the second for the missing `github-actions` entry.

## Consequences

- Positive: fixes within a major arrive without a pull request.
- Positive: one form across the workflows, held by a check.
- Negative / trade-offs: a repointed tag of `actions/*` runs before anyone sees a diff. The
  project accepts that for GitHub's own actions.
- Follow-ups: an action of another owner, should one become necessary, comes with an ADR of its
  own.

## Enforcement

- A `[[check]]` table of `nuc.toml` runs `nuc sense action-refs --require major-tag` on every run
  of `nuc gate`. The sensor fails on every `uses:` line outside the major tag form. It also fails
  on a missing `github-actions` entry in `.github/dependabot.yml`.
- The check `.github/scripts/check-action-refs.sh` fails on an action whose owner is neither
  `actions` nor `hivevm`.
- The self-test `.github/scripts/test-check-action-refs.sh` cites this ADR with
  `Verifies: SEC-action-references-by-nuc-sense`. It fails when the sensor's table lacks
  `--require major-tag`.
- A `[[check]]` table of `nuc.toml` runs the check, and another its self-test, on every run of
  `nuc gate`.
