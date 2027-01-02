# Ticket: G-2 names the routing address beside the management address

<!-- Cut from docs/plan/ospf-and-bgp-neighbours/spec.md on 2027-01-01. Decision 2 of the
     maintainer's answers of 2027-01-01: G-2 takes the wording "management or routing address",
     and the maintainer lands the change of the specification. The agent drafts it here
     (NUC-documents-are-fixed §2). Ticket 05 waits for it. -->

## What to build

The maintainer lands the reworded G-2 in `docs/SPECIFICATION.md`, as this draft proposes:

> 2. **G-2** — When a device reports a neighbour whose management or routing address lies in an
>    allowed range, the system shall query that neighbour in the same run, once, within the
>    configured hop limit; a neighbour outside the ranges shall be recorded but not queried.

in place of

> 2. **G-2** — When a device reports a neighbour whose management address lies in an allowed
>    range, the system shall query that neighbour in the same run, once, within the configured hop
>    limit; a neighbour outside the ranges shall be recorded but not queried.

A routing address is the address of an OSPF or BGP neighbour that the router reports: the
neighbour's interface address on the shared link, or the address its BGP session runs to. It is
never a router ID (decision 2). The ticket adds *Routing address* to `docs/GLOSSARY.md` with this
definition, so that G-2 uses a term the glossary holds.

**The ADRs whose basis it moves.** The draft finds none among the accepted ADRs, and the maintainer
judges it in the same review, since an agent must not judge that alone
(NUC-documents-are-fixed §2):

- API-routing-neighbours, clause 24, rests on the new wording. It is proposed, and its acceptance
  is ticket 07.
- API-endpoints-joined-by-one-device leaves out "a device that queries a resolved address, which
  G-2 does not ask for". A resolved address is neither a management nor a routing address, so the
  sentence stays true.
- API-neighbours-end-at-their-endpoint, clause 21, decides what names no device in discovery. The
  new wording reads it for a routing address too, and changes none of its rules.

The tests that cite G-2 stay valid, since the new wording keeps the management address.

## Acceptance criteria

- [ ] Given `docs/SPECIFICATION.md`, when `git diff <base>...HEAD -- docs/SPECIFICATION.md` runs,
      then it changes the lines of G-2 alone, as drafted or as the maintainer words it, and the
      maintainer landed it. `git diff <base>...HEAD -- docs/GLOSSARY.md` adds *Routing address*
      alone.
- [ ] Given the commit of the change, when its message is read, then it names API-routing-neighbours
      as resting on it, and names each accepted ADR the maintainer finds moved, or says that none
      is.
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ crates/` shows nothing, and
      `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `docs/SPECIFICATION.md` (G-2), `docs/GLOSSARY.md` (*Routing address*).
- `docs/adr/NUC-documents-are-fixed.md` clause 2.
- `docs/adr/API-routing-neighbours.md` clause 24; the *Out of scope* of
  `docs/adr/API-endpoints-joined-by-one-device.md`;
  `docs/adr/API-neighbours-end-at-their-endpoint.md` clause 21.
- The golden path: ticket 05 of proto-snmp-on-the-async-snmp-release, a specification change the
  maintainer lands.

## Blocked by

- None (can start immediately)

## Mode

with the human. Only the maintainer lands a change of the specification
([NUC-documents-are-fixed §2](../../adr/NUC-documents-are-fixed.md)) and judges which ADR it
moves. Stop: without the maintainer's yes, the session releases its claim, and the ticket stays
open.
