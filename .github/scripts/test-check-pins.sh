#!/usr/bin/env bash
#
# Self-test of .github/scripts/check-pins.sh.
#
# Each case copies the pins of this repository, rust-toolchain.toml, the Dev Container definition,
# and the CI workflow, into a fixture directory, changes one pin, and runs the check against it.
# The copy as it stands passes; a Rust version, a cargo-deny version, a cargo-mutants version, a
# gitleaks version, or a gitleaks checksum that differs fails, and so does a pin that is missing.
# A directory without rust-toolchain.toml or without a Dev Container definition passes with
# nothing to compare. An argument it does not read exits 2.
#
# Verifies: OPS-rust-toolchain-gated-by-nuc OPS-dev-container-with-nuc
# Verifies: SEC-secret-scan-as-declared-check OPS-mutants-as-declared-sensor
# Verifies: NUC-checks-run-by-nuc
#
# Usage:
#     .github/scripts/test-check-pins.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/selftest.sh"
CHECK="$ROOT/.github/scripts/check-pins.sh"

# copy <name> — a fixture with this repository's three files of pins, printed as its path.
copy() {
  local d="$work/$1"
  mkdir -p "$d/.devcontainer" "$d/.github/workflows"
  cp "$ROOT/rust-toolchain.toml" "$d/"
  cp "$ROOT/.devcontainer/devcontainer.json" "$d/.devcontainer/"
  cp "$ROOT/.github/workflows/checks.yml" "$d/.github/workflows/"
  echo "$d"
}

# change <dir> <file> <sed script> — edit one file of the fixture in place.
change() { sed -E "$3" "$1/$2" > "$1/$2.tmp" && mv "$1/$2.tmp" "$1/$2"; }

# shellcheck disable=SC2317,SC2329 # run by check
passes() { bash "$CHECK" --root "$1" > /dev/null 2>&1; }
# shellcheck disable=SC2317,SC2329 # run by check
fails() { bash "$CHECK" --root "$1" > /dev/null 2>&1; (($? == 1)); }

check "the pins of this repository agree" passes "$(copy same)"

bash "$CHECK" --root "$(copy extra)" --unknown > /dev/null 2>&1
check "an argument it does not read exits 2" test "$?" -eq 2

d="$work/none"; mkdir -p "$d"
check "without rust-toolchain.toml the check passes" passes "$d"

d="$(copy nocontainer)"; rm "$d/.devcontainer/devcontainer.json"
check "without a Dev Container definition the check passes" passes "$d"

d="$(copy rust)"
change "$d" rust-toolchain.toml 's/^channel = "[^"]+"/channel = "0.1"/'
check "a Rust version that differs from the Feature's fails" fails "$d"

d="$(copy feature)"
change "$d" .devcontainer/devcontainer.json '/features\/rust:1"/,/}/s/"version": "[^"]+"/"version": "latest"/'
check "a Rust Feature that names another version fails" fails "$d"

d="$(copy deny)"
change "$d" .github/workflows/checks.yml 's/cargo-deny --version [0-9.]+/cargo-deny --version 0.0.1/'
check "a cargo-deny version that differs in CI fails" fails "$d"

d="$(copy gitleaks)"
change "$d" .devcontainer/devcontainer.json 's#download/v[0-9.]+/#download/v0.0.1/#'
check "a gitleaks version that differs in the Dev Container fails" fails "$d"

d="$(copy sum)"
change "$d" .github/workflows/checks.yml 's/[0-9a-f]{64}/0000000000000000000000000000000000000000000000000000000000000000/'
check "a gitleaks checksum that differs in CI fails" fails "$d"

d="$(copy missing)"
change "$d" .github/workflows/checks.yml '/cargo-deny --version/d'
check "a cargo-deny pin missing from CI fails" fails "$d"

d="$(copy mutants)"
change "$d" .github/workflows/checks.yml 's/cargo-mutants --version [0-9.]+/cargo-mutants --version 0.0.1/'
check "a cargo-mutants version that differs in CI fails" fails "$d"

d="$(copy mutants-container)"
change "$d" .devcontainer/devcontainer.json 's/cargo-mutants --version [0-9.]+/cargo-mutants --version 0.0.1/'
check "a cargo-mutants version that differs in the Dev Container fails" fails "$d"

d="$(copy mutants-missing)"
change "$d" .devcontainer/devcontainer.json 's/ && cargo install --locked cargo-mutants --version [0-9.]+//'
check "a cargo-mutants pin missing from the Dev Container fails" fails "$d"

summary "Pin check self-test"
