# The pin check reads no version in the CI cache key

**Observed:** The cargo cache key in `.github/workflows/checks.yml` carries `deny-0.22.3` and
`mutants-27.1.0` by hand, and `scripts/host/github/check-pins.sh` reads neither. A raise of a
pin that changes the two install lines and forgets the key restores the old binary,
`command -v cargo-mutants` (or `cargo-deny`) succeeds, and CI runs the old version while the pin
check passes. The review of ticket 04 of the revision of 2026-12-23 found it (finding 5); the
key of cargo-deny stood so before that ticket.

A fix has the pin check compare each version in the cache key with the version the install line
pins, or builds the key from the installed versions.

**Where:** the `key:` and `restore-keys:` of the cargo cache in `.github/workflows/checks.yml`,
and `scripts/host/github/check-pins.sh` with cases in
`scripts/host/github/test-check-pins.sh`.

Drafted: 2026-12-24
