# DEV-agents-merge-bound-green-branches: Once a release of the template admits it, the dispatching session may push, open, merge, and delete a ticket's branch whose hand-off binds the head and whose checks are green, without an instruction per action

- **Status:** 🟡 proposed
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** every push, pull request, merge, and deletion of a remote branch by a coding agent, the dispatching session of the harness ADR, the hand-off commit of a ticket's branch, `nuc sense review-binding`
- **Extends:** NUC-main-only-via-pr §2

## Context

[NUC-main-only-via-pr §2](NUC-main-only-via-pr.md) leaves to a human what leaves the machine. An
agent waits for an instruction before each push and each command of the host's CLI. An
instruction covers the action it names and no next one. A standing instruction may cover only
the claim of a ticket, where the harness ADR grants it.

What the clause prevents today:

- **Publication without a look.** A push is public. A secret that reaches the remote is
  compromised ([`AGENTS.md` §7](../../AGENTS.md#7-secrets)). The instruction is the last moment a
  human can stop a branch before anyone else sees it.
- **A merge nobody chose.** A merge into `main` reaches every clone. Its undoing is a revert, in
  public, after other branches may have built on it.
- **A permission that grows.** An instruction for one push, read as leave for the next, makes
  every later push unasked. The clause names that failure first.

What changed. On 2026-12-22 the maintainer let the dispatching session push a ticket's branch,
open its pull request, and merge it once a fresh review and the checks are green. The maintainer
no longer reviews every pull request
([DEV-agent-harness-of-three](DEV-agent-harness-of-three.md), *Context*). That practice stands in
the Context of the harness ADR, not in a clause, and the base forbids it as a standing
instruction. So the sessions ask instead. Since 2026-12-25 they work each branch to its hand-off
and ask once per batch, naming the branches. The maintainer answers a list nobody but the
sessions read. A ready branch waits until the maintainer is present. Under a cap of three open
tickets ([DEV-agent-harness-of-three §9](DEV-agent-harness-of-three.md)), a waiting branch also
holds a place that the tickets beside it need.

On 2026-12-26 the maintainer asked for a standing permission for four actions on a branch that a
ticket worked unattended: push it, open its pull request, merge it once its checks are green, and
delete the merged remote branch.

What makes a standing permission bearable:

- **The hand-off names a tree, not a promise.** The hand-off commit names the tree and the base
  the last review saw. `nuc sense review-binding` reports whether the hand-off binds the head,
  and lists every commit after that tree
  ([NUC-main-only-via-pr](NUC-main-only-via-pr.md), *Enforcement*). A machine reads at the head
  whether the tree and the base that the hand-off names still stand. Who wrote the trailers no
  sensor can tell. The implementing session writes them. That they
  name what a review saw rests on the dispatching session, which hears the review's report.
- **The remote refuses the worst, where its settings stand as listed.** `CONTRIBUTING.md`
  lists a ruleset on `main` that requires the pull request, the merge commit, the required
  check `checks`, and a branch up to date with `main`, and that blocks force pushes and the
  deletion of `main`. It lists the Code Owners review of `docs/adr/` and `docs/SPECIFICATION.md`
  too. A project with a single maintainer leaves that review off, as the header of
  `.github/scripts/sensor-repo-settings.sh` says. No session of this ADR read the
  remote's settings.
- **The hooks refuse the rest that a file decides.** The pre-push hook refuses a push to `main`.
  Where `nuc` is installed, it also refuses a push while the checks are red
  ([NUC-main-only-via-pr §6](NUC-main-only-via-pr.md)). Without `nuc`, it passes every other push
  with a warning.
- **The unattended ticket already answers for its undoing.** A ticket runs unattended only when a
  test decides its criteria and a wrong result costs one revert
  ([NUC-large-work-is-planned §10](NUC-large-work-is-planned.md)).

What the standing permission costs:

- The last human look before publication goes, for the branches it covers. Only the checks, the
  secret scan, and a fresh review read them before the remote does.
- A wrong merge is noticed after the fact. The maintainer reads it in the report of the
  dispatching session, or in the history of `main`.
- The agent acts with the maintainer's sign-in to the host
  ([NUC-main-only-via-pr §3](NUC-main-only-via-pr.md)). The host cannot tell the agent from the
  maintainer. Where that sign-in may bypass the ruleset, the host's CLI offers the bypass, as
  `gh pr merge --admin` does. In the Dev Container, git's credential helper for the host is the
  host's CLI, so signing the CLI out stops every push and every command of the CLI at once.

What it saves: the batched ask, and the wait for the maintainer's presence of a branch that is up
to date.

What must stay under an instruction per action, and why:

- **A change to any ADR, and to the specification.** Only the maintainer decides them
  ([DEV-agent-harness-of-three §1](DEV-agent-harness-of-three.md),
  [NUC-decisions-are-proposed-then-accepted §5](NUC-decisions-are-proposed-then-accepted.md)).
  Where the Code Owners review is on, it blocks such a merge on the remote. The agent would act
  with the maintainer's sign-in there, so the block is weaker than it reads.
- **Credential code.** It is never worked unattended
  ([DEV-agent-harness-of-three §11](DEV-agent-harness-of-three.md)), the asset of Q-1.
- **A ticket "with the human".** Its *Mode* already stops for the maintainer.
- **A branch with commits no round read.** Two cases let a fix skip a further review
  ([NUC-main-only-via-pr §8](NUC-main-only-via-pr.md)). The hand-off names them, and the human
  who decides the merge reads them. Under a standing permission nobody would. Clause 2 keeps such
  a branch out: the trailers name the tree before the fix, so the sensor lists the fix.
- **A rewrite or a force push.** It loses what a review saw, and the remote's history with it.
- **A merge into anything but `main`, and a merge by another method.** A `feat/` branch
  integrates on the human's instruction ([NUC-main-only-via-pr §5](NUC-main-only-via-pr.md)). A
  squash or a rebase merge drops the hand-off commit.
- **A branch that changes what judges it.** A branch that changes the hooks, the workflows, a
  script, a skill, the Dev Container, or a configuration a check or hook reads would be judged by
  its own changed judges. `nuc gate` runs the `[[check]]` tables of `nuc.toml`. They call scripts
  under `scripts/` and `.github/scripts/`, and the self-test of a script under `.agents/skills/`.
  Those scripts source `.agents/lib/` and `scripts/lib/`, so no edge between these paths holds.
  `nuc.toml` also turns on the rules of `nuc check` and of the hooks, and `.gitleaks.toml`
  configures the secret scan. `clippy.toml` and `rust-toolchain.toml` configure the build check, and
  `.claude/` configures every later session.

The record's mechanics bound the form:

- No project ADR may supersede a `NUC-` ADR ([NUC-base-is-fixed §1](NUC-base-is-fixed.md)).
  The rule `docs/adr-supersessions` of `nuc check` fails a `Supersedes:` field that names one.
  So a successor of NUC-main-only-via-pr as a whole, restating its other clauses, is not open to
  this project.
- The one form for one clause of the base is an `Extends:` or a `Narrows:` field
  ([NUC-base-is-fixed §1](NUC-base-is-fixed.md)), as
  [OPS-dev-container-with-nuc](OPS-dev-container-with-nuc.md) extends a clause of another `NUC-`
  ADR.
- An extension must not contradict its clause.
  [NUC-main-only-via-pr §2](NUC-main-only-via-pr.md) says that a standing instruction may
  cover *only* the claim of a ticket. Its *Latitude* leaves a project only whether the harness
  grants that one. A standing permission for the push, the pull request, the merge, and the
  deletion widens the clause past its "only". Read plainly, it contradicts the clause.
- A project that must contradict a `NUC-` clause forks the template
  ([NUC-base-is-fixed §1](NUC-base-is-fixed.md)). The template corrects its own clause in place,
  and a release ships it
  ([NUC-decisions-are-proposed-then-accepted §6](NUC-decisions-are-proposed-then-accepted.md)).

So this ADR is written as an extension of [NUC-main-only-via-pr §2](NUC-main-only-via-pr.md).
Its clause 7 holds the grant back until the template's clause admits it. The ADR stays proposed
until then. The release changes the meaning of the clause. When a cited `NUC-` clause changes its
meaning, the project must supersede its ADR
([NUC-decisions-are-proposed-then-accepted §6](NUC-decisions-are-proposed-then-accepted.md)). So
an acceptance before the release would buy nothing and force a supersession at the release. A
backlog entry records the finding for the template
([NUC-template-learns-from-projects §1](NUC-template-learns-from-projects.md)). Its draft lies
apart, and only a human sends it
([NUC-template-learns-from-projects §4](NUC-template-learns-from-projects.md)).

The quality goals that weigh on it:

- **Q-1**: the credential code stays with the maintainer in every session, landing included.
- **Q-3**: what reaches `main` is the tree the hand-off names and the checks passed, read at the
  head.

## Decision

We will let the dispatching session land a bound, green ticket branch on `main` without an
instruction per action.

1. **Grant.** Clauses 2 and 3 decide the branches this clause covers. On such a branch, the
   dispatching session of the harness ADR may take these actions without an instruction each:
   - push the branch to the remote, through the pre-push hook and without force;
   - open its pull request into `main` with the host's CLI;
   - read the state of that pull request and of its required checks with the host's CLI;
   - merge that pull request into `main` as a merge commit, at the head the review bound;
   - delete the merged branch on the remote.

   The dispatching session must not pass the grant to a session it starts.
2. **Conditions.** Each of these must hold before the push, before the pull request is
   opened, and before the merge:
   - The branch is the claim of a ticket under `docs/plan/`. The ticket file at the merge base
     of the branch with the remote's `main` carries a *Mode* that starts with `unattended`
     ([NUC-large-work-is-planned §10](NUC-large-work-is-planned.md)).
   - The dispatching session started the ticket's implementing session and its reviewing
     session as [DEV-agent-harness-of-three](DEV-agent-harness-of-three.md) says.
   - The head of the branch is its hand-off commit
     ([NUC-main-only-via-pr §8](NUC-main-only-via-pr.md)).
   - The `Reviewed-tree:` and `Reviewed-base:` trailers of the hand-off commit name the tree
     and the base that the reviewing session reported to the dispatching session.
   - The dispatching session has fetched the remote's `main`. The branch is up to date with it:
     its merge base with the remote's `main` is the head of that `main`.
   - `nuc sense review-binding`, run at the head against that `main`, reports that the
     hand-off binds. It lists no commit, no merge, and no moved base.
   - Before the merge, the required checks of the pull request are green at that head.

   Before the deletion, the dispatching session must have fetched the remote's `main`, and
   that `main` must hold the head the merge took. No other condition applies to the deletion.

   Where a condition fails, the dispatching session must stop and ask the maintainer.
3. **Exclusions.** Clause 1 does not cover a branch that does any of these:
   - changes a file under `docs/adr/`;
   - changes `docs/SPECIFICATION.md`;
   - changes a file under `docs/plan/`, except that it deletes the file of its own ticket;
   - changes code that [DEV-agent-harness-of-three §11](DEV-agent-harness-of-three.md) keeps
     with the maintainer, a path that the *Applies to* of
     [SEC-credentials-sealed-in-sqlite](SEC-credentials-sealed-in-sqlite.md) names included,
     `Cargo.toml` and `deny.toml` among them;
   - changes a file under `scripts/`, `.agents/skills/`, `.agents/lib/`, `.githooks/`,
     `.github/`, `.github/scripts/` included, or `.devcontainer/`;
   - changes `nuc.toml`, `.gitleaks.toml`, `clippy.toml`, or `rust-toolchain.toml`;
   - changes a file under `.cargo/` or `.claude/`.
4. **What stays.** An agent must wait for an instruction per action for each of these, on every
   branch:
   - a rewrite of history, a force push, and a deletion of anything but a merged remote branch;
   - a merge into a branch other than `main`, a `feat/` branch included;
   - a merge by another method than a merge commit;
   - an update of a branch with `main`, by a merge or by a rebase;
   - the release of a claim in the local repository;
   - a merge that bypasses a requirement of the ruleset, as `gh pr merge --admin` does;
   - the host's auto-merge;
   - every other command of the host's CLI.
5. **Report.** The dispatching session must name each branch it landed under clause 1 in its
   next report to the maintainer. The report must give the pull request and the merge commit.
6. **Withdrawal.**
   - The maintainer may withdraw the grant by an instruction to the dispatching session.
   - From that instruction on, the session must take no action of clause 1 without an
     instruction per action.
   - The maintainer withdraws the grant for good by an ADR that supersedes this one.
7. **Force.** Clause 1 grants nothing while
   [NUC-main-only-via-pr §2](NUC-main-only-via-pr.md) limits a standing instruction to the claim
   of a ticket. The maintainer may accept this ADR only once the project carries a release of the
   template that admits the grant. Until then the ADR must stay proposed.

**Out of scope:**

- the claim of a ticket and its push, which the harness ADR and
  [NUC-main-only-via-pr §2](NUC-main-only-via-pr.md) already decide;
- the review itself and what makes a hand-off bind
  ([NUC-main-only-via-pr §8](NUC-main-only-via-pr.md));
- a branch that is no ticket's, such as a branch of ADRs or a design revision's own branch;
- the repository settings, which `CONTRIBUTING.md` lists.

## Latitude

None.

## Alternatives considered

- **A successor of NUC-main-only-via-pr as a whole, restating its other clauses** — the form the
  request named. No project ADR may supersede a `NUC-` ADR
  ([NUC-base-is-fixed §1](NUC-base-is-fixed.md)), and the rule `docs/adr-supersessions` of
  `nuc check` fails it.
- **A successor of DEV-agent-harness-of-three with the grant as a clause** — the harness ADR is
  the one ADR in the role `harness` ([NUC-base-is-fixed §3](NUC-base-is-fixed.md)), and
  [NUC-main-only-via-pr §2](NUC-main-only-via-pr.md) names it as the grantor of the claim. A
  successor restates eleven clauses for one, three days after the last supersession. An ADR beside
  it keeps the grant apart and withdrawable on its own.
- **No ADR until the release** — the finding goes to the template alone, and the project writes
  the grant once a release admits it. The conditions and exclusions would then live only in a
  draft nobody reviews, and the release would find no proposal of the project to fit.
- **An extension in force at once** — no wait for the template. It contradicts the "only" of
  [NUC-main-only-via-pr §2](NUC-main-only-via-pr.md), and the review judges an extension that
  contradicts its clause.
- **A fork of the template** — the project then owns the clause. It takes up no release by
  replacing files any more, and every later release merges by hand.
- **The batched ask of today** — within the clause as it stands. The maintainer answers a list that
  only the sessions read, and every branch waits for the maintainer's presence while `main` moves.
- **One instruction per branch at its dispatch** — the maintainer names the four actions for the
  ticket's branch when it is dispatched, on the conditions of clause 2. It names each action, so
  it reads as within the clause. It still asks once per ticket, and it is given before the branch
  exists.
- **A standing instruction for every push** — NUC-main-only-via-pr rejects it, since work leaves
  the machine unseen. This grant is bound to a reviewed head and green checks instead.
- **The host's auto-merge, enabled when the pull request opens** — the host merges once the
  required checks pass. It reads the checks alone, not the binding of the review at the head.
- **A permission in the agent's own configuration** — quick to write. It enforces nothing
  ([NUC-main-only-via-pr §7](NUC-main-only-via-pr.md)).
- **Branches of ADRs and of the specification included** — the maintainer decides them. No setting
  of the remote is known to hold them back from the maintainer's own sign-in.
- **A required approval on the ruleset as the switch of withdrawal** — a setting every session
  hits. With the agent signed in as the maintainer, it blocks the maintainer's own merges too.

## Sources / Prior art

- [NUC-main-only-via-pr](NUC-main-only-via-pr.md), its clauses 2 to 8, and its sources on
  merge methods and rulesets.
- [NUC-base-is-fixed §1](NUC-base-is-fixed.md) and the rule `docs/adr-supersessions` of
  `nuc check`, read by `nuc explain docs/adr-supersessions` on 2026-12-27: no supersession of a
  `NUC-` ADR, and the clauses of `Extends:`.
- The *Enforcement* of [NUC-main-only-via-pr](NUC-main-only-via-pr.md) and
  [`AGENTS.md` §5](../../AGENTS.md#5-quality-bar--definition-of-done): what binds, and what
  `nuc sense review-binding` lists.
- The section *Repository settings* of `CONTRIBUTING.md`: the ruleset on `main`.
- GitHub CLI, `gh pr merge --help`, read on 2026-12-26 in the Dev Container: `--merge`,
  `--match-head-commit SHA` ("Commit SHA that the pull request head must match to allow merge"),
  `--delete-branch`, which deletes the local branch as well as the remote one, `--admin` ("Use
  administrator privileges to merge a pull request that does not meet requirements"), and
  `--auto`.
- The header of `.githooks/pre-push`: what the shim refuses with `nuc` and without it.
- `git config --get-regexp credential` in the Dev Container: `gh auth git-credential` is the
  credential helper for the host.
- Addy Osmani, *Agentic autonomy levels* —
  <https://addyosmani.com/blog/agentic-autonomy-levels/>, as the harness catalogue cites it: how
  quickly a wrong result is noticed, how cleanly it is undone, what would prove it right.

## Consequences

- Positive: a ticket's branch that is up to date with `main` lands when it is ready, not
  when the maintainer is present.
- Positive: the maintainer's load stays on decisions, as the harness ADR intends.
- Positive: the sensor reads at the head whether the tree and the base of the hand-off
  still stand. That a review wrote them rests on the dispatching session.
- Negative / trade-offs: no human looks at a covered branch before it is public. A secret that
  the scan misses leaves with it.
- Negative / trade-offs: a wrong merge is found after it, and undone by a revert in public.
- Negative / trade-offs: a branch whose `main` moved still waits for the maintainer. Clause 4
  keeps its update under an instruction, and the update costs a review of the whole branch.
  Of several branches dispatched from one base, the grant lands the first.
- Negative / trade-offs: a ticket that adds a dependency changes `Cargo.toml`, so clause 3 keeps
  its branch under an instruction.
- Negative / trade-offs: the host sees the maintainer act. Its history cannot tell what the agent
  merged from what the maintainer did; the report of clause 5 can.
- Negative / trade-offs: nothing is granted until the template changes
  [NUC-main-only-via-pr §2](NUC-main-only-via-pr.md). Until then the batched ask stays, and the
  ADR stays proposed.
- Follow-ups: a script that decides clauses 2 and 3 from the tree, with a self-test.
- Follow-ups: whether the sensor of the review binding becomes a check for this grant
  ([NUC-checks-run-by-nuc §4](NUC-checks-run-by-nuc.md)).
- Follow-ups: the finding about the template on the latitude of
  [NUC-main-only-via-pr §2](NUC-main-only-via-pr.md).

## Enforcement

A check can decide these parts:

- whether the head keeps the tree and the base the hand-off commit names, with no commit
  unread: `nuc sense review-binding` (clause 2). It reports and fails nothing today;
- whether the *Mode* of the ticket file at the merge base starts with `unattended`: a read of
  that file at the merge base (clause 2);
- whether the branch is up to date with the fetched `main`: a comparison of the merge base with
  the head of that `main` (clause 2);
- whether the branch changes a path that clause 3 names: a diff against the merge base, for the
  paths it names by path;
- whether the merge is a merge commit into `main`, after the required checks: the ruleset on
  `main`, which `.github/scripts/sensor-repo-settings.sh` reads (clause 1).
  The ruleset holds this only for a sign-in that may not bypass it;
- whether the merge took the head the review bound: the host refuses a merge whose head differs
  from the commit given by `--match-head-commit`. That is a tool's behaviour, defence in depth.

No test cites this ADR yet. The script that decides clauses 2 and 3 is a follow-up. Its
self-test will cite this ADR with a `Verifies:` marker, as
[NUC-decisions-cite-tests](NUC-decisions-cite-tests.md) asks.

**Not mechanically decidable:** the review and the maintainer hold these:

- whether a push ran through the pre-push hook and without force (clause 1). A bypass
  leaves nothing a check reads ([NUC-main-only-via-pr §6](NUC-main-only-via-pr.md));
- whether the ticket's sessions ran unattended as the harness ADR says (clause 2). No file holds
  the model of a session or the presence of the maintainer;
- whether a fresh reviewing session reported the tree and the base that the trailers name
  (clause 2);
- whether the code is credential code beyond the paths named: the store of credentials in a
  port is a judgement, not a path (clause 3);
- whether the answers of the ticket's *Mode* to
  [NUC-large-work-is-planned §10](NUC-large-work-is-planned.md) are true: the text is read, not
  matched (clause 2);
- whether the report named each landed branch (clause 5);
- whether a withdrawal was heard and kept: it lives in a session, not in the tree (clause 6);
- whether the project carries a release of the template that admits the grant (clause 7). The
  release line of the README names the release, the text of that release decides, and the
  maintainer reads it at the acceptance.
