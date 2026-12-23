# DEV-agent-harness-of-three: Claude Code works tickets in parallel under a cap of three, Opus implements and Fable reviews, and credential code is never worked unattended

- **Status:** 🟢 accepted
- **Date:** 2026-12-23
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** every change made by a coding agent, the dispatch of tickets under docs/plan/, and every review
- **Supersedes:** [DEV-agent-harness](DEV-agent-harness.md)
- **Role:** harness

## Context

The project is complex: its work spans many sessions, its core and its adapters can be cut into
tickets on either side of a port
([ARC-ports-and-adapters](ARC-ports-and-adapters.md)), and the specification names assets worth
protecting ([Threats & Forbidden Actions](../SPECIFICATION.md#threats--forbidden-actions)). One
maintainer decides every ADR and every change to the specification, and at first reviewed what
reached `main`. With agents, the bottleneck moves from writing to reviewing. So the open agent work
must stay within what one person can review.

The [harness catalogue](../../.agents/skills/propose-adr/concepts/harness.md) offers three forms:
one agent with the human reviewing every change, implementer and reviewer apart, and parallel
tickets under a cap. The maintainer chose parallel tickets under a cap of two, Opus 5.5 to
implement, and Fable 5.2 to review. Of the parts the threats protect, the maintainer chose to keep
the credential code (Q-1) away from unattended work. That was
[DEV-agent-harness](DEV-agent-harness.md).

Two things changed on 2026-12-22 and 2026-12-23:

- The maintainer let the dispatching session push a ticket's branch, open its pull request, and
  merge it once a fresh review and the checks are green. He no longer reviews every pull request
  himself. He decides the ADRs, the changes to the specification, and the questions a review
  leaves open. The review load a third branch adds falls on a fresh session, not on him.
- The tickets of the first feature spec form one serial chain, each blocked by the one before.
  Under a cap of two, the chain holds one place, and a single place is left for every ticket
  beside it: a ticket of another protocol, the tickets of a design revision, and a normalization.
  On 2026-12-23 such tickets waited while the chain waited on a decision outside the repository.

The maintainer asked on 2026-12-23 for the cap to rise to three.

The quality goals that weigh on the harness:

- **Q-1**: a mistake in the handling of credentials leaks the most valuable asset, so that code
  gets the maintainer's attention in every session.
- **Q-3**, **Q-7**, and **Q-8**: authentication, the parsers of device data, and the reachability
  answer are guarded by tests and the review, not by keeping agents away.

## Decision

We will work tickets with Claude Code in parallel under a cap of three, Opus implementing and Fable
reviewing, never unattended on credential code.

1. The maintainer, Markus Brigl, must decide every ADR and every change to the specification. The
   code owners of `docs/adr/` and `docs/SPECIFICATION.md` must name exactly the maintainer.
2. A session that implements must run Claude Code with the model `claude-opus-5-5`, except as
   clause 4 allows.
3. A session that reviews must run Claude Code with the model `claude-fable-5-2`, except as
   clause 4 allows. It must run in a fresh context that did not write the change.
4. A session may run Claude Code with the model `claude-haiku-5-5` for three kinds of work:
   - a search whose answer is a conclusion;
   - a light review;
   - a ticket that takes no decision.
5. The dispatching session must start each implementing session without a human by this command,
   run in the ticket's worktree:
   `claude -p --model claude-opus-5-5 --permission-mode auto "<prompt naming the ticket path>"`.
6. The dispatching session must start each reviewing session by the same command with the model
   `claude-fable-5-2` and a prompt that invokes the `review` skill.
7. A session may continue an earlier session by `claude --resume <session-id>`.
8. Each parallel session must work in a git worktree of its own under `.scratch/`, in the one Dev
   Container.
9. The open agent work must not exceed three tickets at once. A ticket counts as open from its claim
   until its pull request is merged or closed.
10. The claims on tickets must be made in the local repository. No remote holds claims, because one
    maintainer dispatches from one clone.
11. An agent must not work unattended on code that stores, encrypts, decrypts, assigns, or hands out
    credentials, however small the ticket. Such a ticket must carry a *Mode* that stops for the
    maintainer.

**Out of scope:**

- Agents other than Claude Code. A second agent joins by an ADR that supersedes this one.
- The Dev Container and how its toolchain is installed, which the environment decides.
- The second maintainer, whose arrival changes who decides and who owns which part.

## Latitude

- The prompt each dispatched session gets, beyond naming its ticket. The `work-tickets` skill
  shapes it, and it needs no ADR.
- A model's newer version of the same family. A newer Opus or Fable version may replace the one
  named here by a commit that changes this ADR while it is proposed, or by a superseding ADR once
  it is accepted.

## Alternatives considered

- **One agent, the human reviews every change** — the smallest form of the catalogue. It keeps
  work serial and puts every review on the maintainer, so a project of this size waits on one
  person twice.
- **Implementer and reviewer apart, serial** — a fresh reviewer of another model without parallel
  sessions. It holds the quality, but leaves the tickets on either side of a port in a queue that
  need not exist.
- **Keep the cap of two** — [DEV-agent-harness](DEV-agent-harness.md). It rejected three
  because one maintainer reviewed every pull request, so a third branch waited for his review.
  Since the maintainer let a fresh review and the checks merge a ticket, that wait is gone. What
  is left of the cap of two is the queue beside the serial chain.
- **A cap of four or more** — more throughput again. Each place costs a review session and a
  rebase on every merge before it. The questions a review leaves open still reach one maintainer,
  and more branches at once put more of them before him at once.
- **Two for the chain, one more for side work only** — a cap by kind of ticket. It says the same
  as a cap of three while the chain holds at most one ticket, and it needs a rule for what side
  work is, which no check decides.
- **Fable 5.2 implements, Opus 5.5 reviews** — the stronger model writes. The review is the
  sensor that catches what no check decides, so the stronger model sits there.
- **One model for both** — simpler. A reviewer of the same model shares the implementer's blind
  spots more often than one of another model.
- **Keep authentication, the parsers, and the reachability answer away from unattended work as
  well** — the maintainer chose only the credential code. Q-7, Q-8, and Q-3 each have tests that
  decide them, and the review reads every change.

## Sources / Prior art

- The [harness catalogue](../../.agents/skills/propose-adr/concepts/harness.md) and the
  [`work-tickets`](../../.agents/skills/work-tickets/SKILL.md) skill.
- The command line of Claude Code, read on 2026-12-22 from `claude --help` in the Dev Container:
  `-p` (`--print`) for a session without a human, `--model`, `--permission-mode` with the mode
  `auto`, and `--resume <session-id>`.
- The model identifiers of the Claude 5 family: `claude-fable-5-2`, `claude-opus-5-5`, and
  `claude-haiku-5-5`.
- Birgitta Böckeler, *Harness engineering* —
  <https://martinfowler.com/articles/harness-engineering.html>.

## Consequences

- Positive: three tickets move at once, so the tickets beside a serial chain no longer wait for
  the one place the chain leaves.
- Positive: the maintainer's load stays on decisions. A fresh review session reads each branch,
  and the questions it leaves open reach him batched.
- Positive: every change gets a review by a model other than the one that wrote it.
- Positive: the credential code, the asset of Q-1, always has the maintainer in the session.
- Negative / trade-offs: each parallel session pays its own start and its own review, so the
  harness saves time, not tokens.
- Negative / trade-offs: branches that touch the same crate or the same plan file collide, and
  each one merged later pays a rebase. With three open, a branch can pay two.
- Negative / trade-offs: more tokens at once. A third session and its reviews run beside the
  other two.
- Negative / trade-offs: the permission mode `auto` lets an agent act without asking. The git
  hooks and the review are what stop a wrong change, not the agent's own configuration.
- Follow-ups: the environment must give the toolchain to every worktree under `.scratch/`, and
  the test runner must leave `.scratch/` out.
- Follow-ups: the first feature spec marks the tickets that touch credentials with a *Mode* that
  stops for the maintainer.

## Enforcement

- The git hooks and the required check `checks` refuse a red change from every session alike.
- The frontier sensor `scripts/sensor-plan-frontier.sh` lists the claimable tickets for the
  dispatching session.

**Not mechanically decidable:** the rules of this harness are decided outside the tree. They
cover who reviews, which model a session runs, how many tickets are open, and what runs
unattended. No file the
repository holds can see the model of a session or whether the maintainer was present. The
maintainer holds them in the questions each review leaves him and in the pull requests he reads.
