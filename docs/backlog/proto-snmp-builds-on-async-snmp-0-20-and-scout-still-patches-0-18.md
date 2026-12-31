# proto-snmp builds on async-snmp 0.20, and Scout still patches in IMEdge's copy of 0.18.1

**Observed:** On 2026-12-31 the IMEdge session told this project that proto-snmp builds on the
async-snmp 0.20.2 release from crates.io from IMEdge `main` 5f64ce79 on (IMEdge PR #77, its
hand-off commit 20a54cf7, section *Doubts*). The patched copy of 0.18.1 under IMEdge's `vendor/`
is gone, and proto-snmp's public API is unchanged. Scout still pins proto-snmp at rev 163a4ed,
replaces async-snmp under `[patch.crates-io]` by that copy, and its test agents name
`async-snmp = "=0.18.1"`, as the ADR API-snmp-through-proto-snmp decides in
[API-snmp-through-proto-snmp §2](../adr/API-snmp-through-proto-snmp.md),
[API-snmp-through-proto-snmp §3](../adr/API-snmp-through-proto-snmp.md), and
[API-snmp-through-proto-snmp §4](../adr/API-snmp-through-proto-snmp.md).
Taking up 0.20 needs a superseding ADR
([API-snmp-through-proto-snmp §8](../adr/API-snmp-through-proto-snmp.md)):
the patch entry goes, and the note says that a dependency on proto-snmp in the form IMEdge's
`crates/proto-snmp/README.md` names is enough.

Of the note's other points, one bears on Scout's code and two were held against the tree. None
is verified here.

- `ENGINE_KNOWN_FOR`, 240 s, counts from a target's last authenticated v3 answer, on the
  premise that each such answer renews the 300 s for which the library keeps the engine
  (2d393a9). The note says that 0.20 keeps the 300 s, but reusing a mapping does not extend it.
  Under 0.20 the 240 s would count from when the engine was first learned, else a request may
  skip a discovery the library needs and take one slot of the pace where it takes two.
- Walks reject a NULL, and an SNMPv1 Counter64, that 0.18 let through. The reader sends no
  walk: it reads a column by GetBulk steps of its own (`Agent::column`), and it speaks v2c and
  v3 alone. The note does not say whether 0.20 checks the bindings of a GetBulk answer the same
  way.
- Each UDP endpoint keeps at most `Settings::parallel` requests open, and 0.20 adds a cap of
  1024. The reader leaves `parallel` at proto-snmp's default (`Open::new`) and sends each query
  to one target.

The note's points on notifications and informs do not touch Scout, which receives neither. A
rejected v3 credential still ends in a timeout, as under 0.18, so the reader still cannot tell it
from a silent device.

Whether 0.20 still keeps 100 000 engines, the premise of `MOST_ENGINES`, is not stated in the
note. The ADR's *Context* records that 0.20.0 accepts a whole block of padding after DES and
still refuses it after 3DES, and `crates/adapter-snmp/tests/des_padding.rs` decides both. A
second note of the IMEdge session, also of 2026-12-31, says that 0.20.2 reads both:

- 0.20.2 (tag v0.20.2, 49026fb) accepts eight octets of padding after a scoped PDU that ends on
  a block boundary, for DES and 3DES: `accepts_nonstandard_padding` in `src/message/v3.rs`, by
  the switch `scoped_pdu_nonstandard_padding`. The default decode configuration turns it on
  (`src/compatibility.rs`), and a strict one turns it off.
- IMEdge's ADR `OPS-async-snmp-from-its-release` decides, in its section 3, that proto-snmp
  decodes v3 answers with a configuration that accepts the padding and must not turn the strict
  one on.
- IMEdge's test `des_and_3des_answers_with_a_whole_padding_block_are_read` in
  `crates/proto-snmp/tests/des_padding.rs` fails where async-snmp drops such an answer.
  The note says that `cargo test -p proto-snmp` runs it in a consumer's workspace too.
  `check-build.sh` does not run that command.

So, the note says, the copy's padding change has no successor, and Scout must keep the default
configuration if it sets async-snmp's decoding itself. Nothing of the second note is verified
here: neither 0.20.2 nor IMEdge's tree was read. The note does not say whether Scout's own test
stays. The superseding ADR decides that. IMEdge names the pacing as a candidate for
the SNMP crate once the protocol crates move to hivevm/netproto. The dispatcher filed this entry
on the maintainer's instruction of 2026-12-31, to be taken up after
vlans-aggregates-and-spanning-tree.

**Where:** `[patch.crates-io]` of `Cargo.toml`; `crates/adapter-snmp/Cargo.toml`;
`ENGINE_KNOWN_FOR`, `MOST_ENGINES`, and `Engines` in `crates/adapter-snmp/src/session.rs`;
`crates/adapter-snmp/tests/des_padding.rs`; the async-snmp entry of `NOTICE`; the checks of
[API-snmp-through-proto-snmp §3](../adr/API-snmp-through-proto-snmp.md) and
[API-snmp-through-proto-snmp §4](../adr/API-snmp-through-proto-snmp.md)
in `crates/app/tests/architecture.rs`;
`docs/adr/API-snmp-through-proto-snmp.md`.
