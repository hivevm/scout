# No case holds the secret scan's config against gitleaks's own lookup

**Observed:** `scripts/check-secrets.sh:41` passes `--config .gitleaks.toml` to gitleaks where the
file exists. With that line removed, so that `--config` is never passed, every case of
`scripts/test-check-secrets.sh` still passes: gitleaks 8.30.1 reads `<target>/.gitleaks.toml` by
itself (`gitleaks git --help`, precedence 4), and only `GITLEAKS_CONFIG` and
`GITLEAKS_CONFIG_TOML` outrank it. So the explicit `--config` matters only against those two
variables, and no case sets one. Ticket 04 of triage-2026-12-27b found it and its review
confirmed it (on that ticket's head, 15 of 15 cases pass without the line). That ticket's
criteria keep the check unchanged and ask for no such case, so it left the gap.

**Where:** `scripts/check-secrets.sh:40-41` and `scripts/test-check-secrets.sh`.
