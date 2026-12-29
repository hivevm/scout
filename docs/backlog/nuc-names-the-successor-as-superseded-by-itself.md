# nuc names the successor as superseded by itself

**Observed:** A finding about the template
([NUC-template-learns-from-projects §1](../adr/NUC-template-learns-from-projects.md)). Where a
file cites an ADR that a later one superseded, `nuc check` reports `docs/adr-refs:inactive` with
the successor's name in both places. In the take-up of template release v0.18.0, a tree that
still cited NUC-hooks-run-nuc got "cites 'NUC-hooks-and-index-run-nuc', which is superseded by
NUC-hooks-and-index-run-nuc". The message names the successor where it should name the ADR the
file cites, so the reader has to find the superseded citation on the line by hand. nuc 0.16.2
does this; the review of the take-up confirmed it.

**Where:** the `docs/adr-refs` rule of `nuc check`, in hivevm/nuc-tools, where the finding goes.
