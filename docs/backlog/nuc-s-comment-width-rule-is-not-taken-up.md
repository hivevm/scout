# nuc's comment width rule is not taken up

**Observed:** nuc 0.14.0 brings the rule `comments/width`, which fails a comment line wider than
100 columns. It runs only where `rules` of `nuc.toml` names it. This `nuc.toml` does not, so
`nuc gate` shows "Comment line width" as skipped, and the project holds new lines to 100 columns
by prose alone.

A probe in a throwaway copy of the tree at `ea8039b`, with the rule added to `rules`, made
`nuc check` fail on 22 `[comments/width:wide]` findings in 20 files:

- 17 files under `crates/`, with 19 of the findings; one of the 17 is a `Cargo.toml`
  (`crates/adapter-rest/Cargo.toml:19`), and `crates/adapter-sqlite/src/lib.rs` and
  `crates/mod-inventory/src/sighting.rs` hold two each;
- `scripts/load-test.sh` and `.github/scripts/check-pins.sh`, one each;
- `.agents/skills/work-tickets/test-claim.sh:99`, 101 columns.

The last file is the template's. A finding about it goes to the template
([NUC-template-learns-from-projects §1](../adr/NUC-template-learns-from-projects.md)), and this
project does not wrap it. Until the template wraps it, a take-up of the rule meets that one line.

**Where:** `rules` in `nuc.toml`, and the 21 lines of this project the probe named. A take-up is a
branch of its own: it wraps those lines, then adds the rule. Found by the branch that moved nuc
from 0.13.0 to 0.14.0 and its review round 1.
