# The parked `NUC-checks-run-by-nuc` fails every hook without nuc

**Observed:** The proposed ADR on the parked branch `docs/nuc-checks-run-by-nuc` says "Fail closed.
A missing `nuc` fails every hook". Since #123,
[NUC-hooks-run-nuc §7](../adr/NUC-hooks-run-nuc.md) has a hook without `nuc` guard `main` and warn
on the rest. The parked ADR has to be revised against that clause before anyone takes the branch
up. The branch itself stays untouched until the human says otherwise.

**Where:** `docs/adr/NUC-checks-run-by-nuc.md` on `origin/docs/nuc-checks-run-by-nuc`, its
clause on a missing `nuc`.
