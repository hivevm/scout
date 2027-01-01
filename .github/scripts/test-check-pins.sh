#!/usr/bin/env bash
#
# Self-test of .github/scripts/check-pins.sh.
#
# Each case copies the pins of this repository, rust-toolchain.toml, the Dev Container definition,
# and the CI workflow, into a fixture directory, changes one pin, and runs the check against it.
# The copy as it stands passes; a Rust version, a cargo-deny version, a cargo-mutants version, a
# gitleaks version, a gitleaks checksum, a ShellCheck version, or a ShellCheck checksum that
# differs fails, and so does a pin that is missing.
# A version of cargo-deny or cargo-mutants in a cache key or in a restore key of CI's cargo cache
# that differs from CI's install line fails, a second key or a restore key after a blank line too,
# and so does a cache key that names none or a cargo cache without restore-keys. A line beside or
# after the restore-keys is no restore key. A checksum outside the gitleaks install is not read as
# gitleaks's.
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

# shellcheck source-path=SCRIPTDIR source=../../scripts/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../scripts/lib/selftest.sh"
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

# add <dir> <file> <regex> <lines> — insert the lines, with \n between them, after the first line
# of one file of the fixture that matches the extended regex.
add() {
  awk -v re="$3" -v text="$4" '{ print } !done && $0 ~ re { print text; done = 1 }' "$1/$2" \
    > "$1/$2.tmp" && mv "$1/$2.tmp" "$1/$2"
}

# shellcheck disable=SC2317,SC2329 # run by check
passes() { bash "$CHECK" --root "$1" > /dev/null 2>&1; }
# shellcheck disable=SC2317,SC2329 # run by check
fails() { bash "$CHECK" --root "$1" > /dev/null 2>&1; (($? == 1)); }
# shellcheck disable=SC2317,SC2329 # run by check
fails_naming() {
  local out rc
  out="$(bash "$CHECK" --root "$1" 2>&1)"; rc=$?
  ((rc == 1)) && [[ "$out" == *"$2"* && "$out" == *"$3"* ]]
}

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

zeros=0000000000000000000000000000000000000000000000000000000000000000
gitleaks_step='/- name: Install gitleaks/,/- name:/'
shellcheck_step='/- name: Install ShellCheck/,/- name:/'

d="$(copy sum)"
change "$d" .github/workflows/checks.yml "${gitleaks_step}s/[0-9a-f]{64}/$zeros/"
check "a gitleaks checksum that differs in CI fails" fails_naming "$d" "gitleaks checksum" "$zeros"

d="$(copy shellcheck)"
change "$d" .devcontainer/devcontainer.json \
  's#shellcheck/releases/download/v[0-9.]+/#shellcheck/releases/download/v0.0.1/#'
check "a ShellCheck version that differs in the Dev Container fails" \
  fails_naming "$d" "ShellCheck version" "0.0.1"

d="$(copy shellcheck-sum)"
change "$d" .github/workflows/checks.yml "${shellcheck_step}s/[0-9a-f]{64}/$zeros/"
check "a ShellCheck checksum that differs in CI fails" \
  fails_naming "$d" "ShellCheck checksum" "$zeros"

d="$(copy shellcheck-sum-container)"
change "$d" .devcontainer/devcontainer.json "/^[[:space:]]*\"shellcheck\":/s/[0-9a-f]{64}/$zeros/"
check "a ShellCheck checksum that differs in the Dev Container fails" \
  fails_naming "$d" "ShellCheck checksum" "$zeros"

d="$(copy shellcheck-missing-ci)"
change "$d" .github/workflows/checks.yml \
  "${shellcheck_step}{/- name: Install ShellCheck/!{/- name:/!d;};}"
check "a ShellCheck pin missing from CI fails" fails_naming "$d" "ShellCheck version" "no pin"

d="$(copy shellcheck-missing-container)"
change "$d" .devcontainer/devcontainer.json '/^[[:space:]]*"shellcheck":/d'
check "a ShellCheck pin missing from the Dev Container fails" \
  fails_naming "$d" "ShellCheck checksum" "no pin"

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

key='/^[[:space:]]*key:[[:space:]]*cargo-/'
restore='/^[[:space:]]*restore-keys:/{n;'

d="$(copy key-deny)"
change "$d" .github/workflows/checks.yml "${key}s/-deny-[0-9.]+-/-deny-0.0.1-/"
check "a cargo-deny version in the cache key that differs from CI's install line fails" \
  fails_naming "$d" cargo-deny "cache key"

d="$(copy key-mutants)"
change "$d" .github/workflows/checks.yml "${key}s/-mutants-[0-9.]+-/-mutants-0.0.1-/"
check "a cargo-mutants version in the cache key that differs from CI's install line fails" \
  fails_naming "$d" cargo-mutants "cache key"

d="$(copy restore-deny)"
change "$d" .github/workflows/checks.yml "${restore}s/-deny-[0-9.]+-/-deny-0.0.1-/;}"
check "a cargo-deny version in the restore-keys alone that differs fails" fails "$d"

d="$(copy restore-mutants)"
change "$d" .github/workflows/checks.yml "${restore}s/-mutants-[0-9.]+-/-mutants-0.0.1-/;}"
check "a cargo-mutants version in the restore-keys alone that differs fails" fails "$d"

d="$(copy key-no-deny)"
change "$d" .github/workflows/checks.yml "${key}s/-deny-[0-9.]+-/-/"
check "a cache key that names no cargo-deny version fails" fails "$d"

d="$(copy key-no-mutants)"
change "$d" .github/workflows/checks.yml "${key}s/-mutants-[0-9.]+-/-/"
check "a cache key that names no cargo-mutants version fails" fails "$d"

d="$(copy restore-missing)"
change "$d" .github/workflows/checks.yml \
  '/^[[:space:]]*restore-keys:/,/^[[:space:]]*- name:/{/- name:/!d;}'
check "a cargo cache without restore-keys fails" fails "$d"

restore_line='^ +cargo-'

d="$(copy restore-blank)"
add "$d" .github/workflows/checks.yml "$restore_line" \
  '\n            cargo-x-deny-0.0.1-mutants-0.0.1-'
check "a second restore key after a blank line with another version fails" fails "$d"

d="$(copy restore-sibling)"
add "$d" .github/workflows/checks.yml "$restore_line" '          lookup-only: false'
check "a key beside the restore-keys is not read as a restore key" passes "$d"

d="$(copy restore-after)"
add "$d" .github/workflows/checks.yml '- name: Install the Rust toolchain' \
  '            # a line deeper than the restore-keys, after them'
check "a deeper line after the restore-keys is not read as a restore key" passes "$d"

d="$(copy key-second)"; stale=cargo-x-deny-0.0.1-
step="      - name: Cache another tool\\n        uses: actions/cache@v6\\n        with:\\n"
step+="          path: x\\n          key: $stale"
add "$d" .github/workflows/checks.yml "$restore_line" "$step"
check "a second cargo cache key with another version fails" fails "$d"

ones=1111111111111111111111111111111111111111111111111111111111111111

d="$(copy sum-other-ci)"
add "$d" .github/workflows/checks.yml 'keyed by what decides their content' \
  "      # sha256 $ones of another file"
check "another checksum above the gitleaks step of CI is not read as gitleaks's" passes "$d"

d="$(copy sum-other-container)"
add "$d" .devcontainer/devcontainer.json 'gitleaks comes from its release' \
  "  // sha256 $ones of another file"
check "another checksum above the gitleaks entry of the Dev Container is not read as gitleaks's" \
  passes "$d"

d="$(copy key-other)"
change "$d" .github/workflows/checks.yml 's/^([[:space:]]*key:[[:space:]]*)cargo-/\1rust-/'
check "a workflow without a cargo cache key fails" fails "$d"

summary "Pin check self-test"
