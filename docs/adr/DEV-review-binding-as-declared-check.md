# DEV-review-binding-as-declared-check: A check that nuc.toml declares fails a pull request whose hand-off no longer binds its head

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `scripts/check-review-binding.sh` and its self-test `scripts/test-check-review-binding.sh`, the `[[check]]` tables of `nuc.toml` that run them, the `env:` of the gate step of `.github/workflows/checks.yml`, the hand-off commit of every branch that a pull request carries
- **Extends:** NUC-main-only-via-pr §8

## Context

[NUC-main-only-via-pr §8](NUC-main-only-via-pr.md) lets a review bind while the head keeps the
tree and the base it saw. A change of the base needs a review of the whole branch. A fix after the
last review needs no further round in two cases, and the hand-off must name the commit of each
such fix and its case. `nuc sense review-binding` reports whether the hand-off binds the head and
fails nothing ([NUC-checks-run-by-nuc §4](NUC-checks-run-by-nuc.md)). This ADR is the decision
that clause asks for before the sensor's report fails a run.

The design revision of 2027-01-01 of the feature spec of G-11 read the merges #190 to #201. Run
on the two parents of each merge, the sensor reports that the review did not bind the head that
merged four times out of twelve:

- #192 and #198: `nuc branch ready` rebased each onto a `main` that had gained #191 or #197. The
  review saw the base `82568dcf` or `44ae597f`; the head stood on `b8f50740` or `a832839f`. No
  review read the new base.
- #193: the commit `2b1a499f` follows the reviewed tree. The hand-off describes the fixes as the
  reviewer's wording and names no commit. The commit renamed a test and added a line of its
  fixture.
- #191: no commit of the branch has the reviewed tree. The hand-off says the fixes take the
  reviewer's wording; they also added citations and a rewrap.

No check read any of it, and the dispatching session merged on green checks. In this revision's
own merges #221 to #226 the sensor reports a binding hand-off at each head but one. At #221 it
lists `98448ddc` after the reviewed tree, and the hand-off names that commit and its case. The
branches of #222, #223, #224, and #226 took a further round after the rebase by
`nuc branch ready`.

On 2027-01-01 the maintainer chose a check over a step of the dispatching session. The check
fails a pull request whose head no longer matches its `Reviewed-tree:` or `Reviewed-base:`.

Two ADRs of this project turned a sensor into a check before.
[SEC-action-references-by-nuc-sense](SEC-action-references-by-nuc-sense.md) declares
`nuc sense action-refs --require`. nuc 0.16.14 refuses `--require` on `review-binding`, so a
script must read the report. [OPS-mutants-as-declared-sensor](OPS-mutants-as-declared-sensor.md)
declares a table that `nuc gate` starts on every run, and its script decides where it works.

The quality goal is **Q-3**: a security team acts on what `main` holds, so the branch that
reaches `main` is the one a review read, or carries a fix the hand-off names.

## Decision

We will fail a pull request whose hand-off commit no longer binds its head, by a check that
`nuc.toml` declares and that reads the report of `nuc sense review-binding`.

1. **The check.** The script `scripts/check-review-binding.sh` must run the sensor on the branch
   the pull request goes into and on the head of the pull request. It must read the report. One
   `[[check]]` table of `nuc.toml` must run the script, and another its self-test.
2. **Base.** The actual base is the merge base of the head with the branch the pull request goes
   into. The check must fail where the `Reviewed-base:` trailer names another commit. It must
   name the reviewed base and the actual one.
3. **Reviewed tree.** The check must fail where no commit between that merge base and the head
   has the tree the `Reviewed-tree:` trailer names.
4. **Commits after the reviewed tree.** The check must name each commit after the last commit
   with the reviewed tree that changes the tree.
   - The hand-off names such a commit by a prefix of its hash of seven characters or more.
   - The check must fail on each such commit that the message of the hand-off commit does not
     name.
   - The check must not fail on a commit that the message names.
   - The check must not judge whether a named commit is one of the two cases of
     NUC-main-only-via-pr §8. The one who merges the pull request judges it.
5. **No hand-off.** The check must fail where the head of the pull request is no hand-off commit.
   - It must say that the head carries no `Reviewed-tree:` and `Reviewed-base:` trailers.
   - It must name each commit after a hand-off commit that stands below the head.
   - This holds for a draft pull request, and for a pull request that a bot opens.
6. **Other findings.** The sensor also reports a merge between the base and the head. It
   reports a commit that changes the text of an ADR together with another path. The check
   must print each such finding. It must not fail on it.
7. **Where it runs.** The gate step of CI hands the checks the base and the head of a pull
   request. The check must read a pull request only in that run.
   - Every other run includes the git hooks and a local `nuc gate`.
   - In every other run, the check must say in one line that it reads no pull request, and pass.
8. **Fail closed.** The check must fail where it cannot read the report.
   - This covers a missing `nuc`, an exit of the sensor other than 0, and a verdict or a finding
     it does not know.
   - This covers a run of CI on a pull request that hands the check no base or no head.
   - It must print the report as the sensor gave it.

**Out of scope:**

- a step of the dispatching session before a merge, which the maintainer did not choose;
- whether a branch is up to date with its target, which the ruleset of `main` holds
  ([Repository settings](../../CONTRIBUTING.md#repository-settings));
- who may merge, and whether an agent may merge without an instruction
  ([NUC-main-only-via-pr §2](NUC-main-only-via-pr.md));
- the hand-offs of tickets on a `feat/` branch before its pull request into `main`.

## Latitude

- The wording the check prints. It needs no ADR.
- A raise of `nuc` that rewords the report: the check and its self-test follow it in the same
  change. It needs no ADR.

## Alternatives considered

- **A step of the dispatching session that runs the sensor before each merge** — no check holds
  it, and a merge by hand skips it. The maintainer chose the check.
- **Name the commits after the reviewed tree, and fail on nothing but the base** — leaves the
  class of #191 and #193 on green checks.
- **Fail on every commit after the reviewed tree** — stricter than clause 8 of the base: each fix
  in the reviewer's wording would cost a further round. #221 would have failed.
- **Run in the local `nuc gate` and the hooks as well** — the hooks run the gate before each
  commit, and a branch at work has no hand-off yet. A local run reads the merge base with a
  fetched `origin/main` that may be stale. The sensor already reports in every local gate.
- **Pass a pull request without a hand-off commit** — such a pull request merges on green checks
  with no review named, as a draft or a bot's pull request would.
- **Read the trailers by git in the script, without the sensor** — no dependence on the wording
  of the report, but a second reading of clause 8 of the base beside `nuc`'s, which can drift
  from it.
- **A `--require` of the sensor, as for `action-refs`** — nuc 0.16.14 has none. The script
  would shrink to a table once a release carries one.

## Sources / Prior art

- `nuc explain review-binding`, nuc 0.16.14, read on 2027-01-01.
- `nuc sense review-binding <first parent> <second parent>` on the merges #190 to #201 and #221
  to #226 of `main`, run on 2027-01-01. On #220, with the merge of #219 as its base, it reports
  a binding hand-off: it compares the trailer with the merge base, not with the base it is given.
- `nuc sense review-binding --require`: nuc 0.16.14 answers with its usage and exit 2.
- The hand-off commits `2355dcc7` (#193), `4620af6c` (#191), `ecaebcdb` (#221), and those of
  #222, #223, #224, and #226, read on 2027-01-01.
- `.github/workflows/checks.yml`: the gate step hands the checks the base and the head of a pull
  request, and the checkout fetches the whole history.
- `CONTRIBUTING.md`, *Integration branches*, step 7: `nuc branch ready` rebases the branch onto
  the remote's `main` where it lacks it.
- The rejected [DEV-agents-merge-bound-green-branches](DEV-agents-merge-bound-green-branches.md),
  whose clause 2 made the report a condition of an unattended merge.

`nuc sense repo-settings`, run on 2027-01-01 on the maintainer's instruction, reported no
ruleset in effect on `main`. The merges #212, #217, and #220 each took a head whose merge
base lay behind `main`. The maintainer then set up the ruleset of
[Repository settings](../../CONTRIBUTING.md#repository-settings): it requires the check
`checks` and a branch up to date with `main`. It does not require the review of Code Owners,
since the project has one maintainer.

## Consequences

- Positive: a pull request whose branch was rebased onto a moved `main` since its review
  fails. The class of #192 and #198 cannot merge on green checks, by a session or by hand.
- Negative / trade-offs: a branch that is not rebased keeps its merge base while `main`
  moves, and the check passes. #212, #217, and #220 merged so. Only the ruleset of `main`
  holds that.
- Positive: each fix after the review stands named at the pull request, where the one who merges
  reads it.
- Negative / trade-offs: each rebase onto a moved `main` costs a review of the whole branch
  before the check passes. Under the cap of three tickets at once, each merge moves the base of
  the others. This revision already paid it at #222, #223, #224, and #226.
- Negative / trade-offs: a fix amended into a reviewed commit leaves no commit with the
  reviewed tree, and clause 3 fails it. Such a fix must be a commit of its own.
- Negative / trade-offs: a pull request of Dependabot fails until a session adds its hand-off,
  on an instruction for the push. A draft pull request of a `feat/` branch shows a red `checks`
  until its hand-off.
- Negative / trade-offs: the check rests on the wording of the sensor. A release of `nuc` that
  rewords it fails every pull request until the check follows.
- Negative / trade-offs: a commit the hand-off names passes, even where it goes beyond the
  reviewer's wording, as `98448ddc` could. The one who merges the pull request reads it.
- Follow-ups:
  - a finding for the template that asks for a `--require` of `review-binding`.

## Enforcement

- The self-test `scripts/test-check-review-binding.sh` must cite this ADR with
  `Verifies: DEV-review-binding-as-declared-check`.
- It must decide on fixture repositories, one case each:
  - a moved base fails and names both bases;
  - a head that keeps the reviewed tree and base passes;
  - a commit after the reviewed tree fails where the hand-off does not name it, and passes where
    it does;
  - a branch without a commit of the reviewed tree fails;
  - a head without a hand-off commit fails;
  - a head above a hand-off commit fails and names the commits after that hand-off commit;
  - a run without a pull request passes with its line;
  - a run of CI on a pull request without a base or a head fails;
  - a report it cannot read fails.
- `nuc gate` runs the two `[[check]]` tables on every run, and the required check `checks` of
  CI holds them on the remote.

**Not mechanically decidable:** whether a commit the hand-off names is one of the two cases of
NUC-main-only-via-pr §8. The one who merges the pull request judges it.
