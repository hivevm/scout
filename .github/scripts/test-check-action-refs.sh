#!/usr/bin/env bash
#
# Self-test of .github/scripts/check-action-refs.sh.
#
# Each case but the last writes a fixture directory with one workflow, runs the check against it,
# and asserts the exit code: major tags of actions and an action of hivevm pass, with one line;
# an action of another owner fails; an argument it does not read exits 2. A local action and a
# container are skipped, a quote before a reference is dropped, and a reference that starts with
# '.' but not with './' is read for its owner. A root without .github/workflows/ passes with a
# line that names it. The last case reads nuc.toml: the table that runs nuc's sensor must carry
# '--require major-tag', since the check leaves the form of a reference to that sensor.
#
# Verifies: SEC-action-references-by-nuc-sense NUC-checks-run-by-nuc
#
# Usage:
#     .github/scripts/test-check-action-refs.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/selftest.sh"
CHECK="$ROOT/.github/scripts/check-action-refs.sh"

# repo <name> <uses line...> — a fixture directory whose one workflow runs the given steps,
# printed as its path.
repo() {
  local dir="$work/$1"; shift
  mkdir -p "$dir/.github/workflows"
  {
    echo "name: Checks"
    echo "on: [pull_request]"
    echo "jobs:"
    echo "  checks:"
    echo "    runs-on: ubuntu-latest"
    echo "    steps:"
    printf '      %s\n' "$@"
  } > "$dir/.github/workflows/checks.yml"
  echo "$dir"
}

# shellcheck disable=SC2317,SC2329 # run by check
passes() { bash "$CHECK" --root "$1" > /dev/null 2>&1; }
# shellcheck disable=SC2317,SC2329 # run by check
fails() { bash "$CHECK" --root "$1" > /dev/null 2>&1; (($? == 1)); }
# shellcheck disable=SC2317,SC2329 # run by check
fails_naming() {
  local out rc
  out="$(bash "$CHECK" --root "$1" 2>&1)"; rc=$?
  ((rc == 1)) && [[ "$out" == *"$2"* ]]
}
# shellcheck disable=SC2317,SC2329 # run by check
passes_naming() {
  local out rc
  out="$(bash "$CHECK" --root "$1" 2>&1)"; rc=$?
  ((rc == 0)) && [[ "$out" == *"$2"* ]]
}
# shellcheck disable=SC2317,SC2329 # run by check
passes_with_one_line() {
  local out rc
  out="$(bash "$CHECK" --root "$1" 2>&1)"; rc=$?
  ((rc == 0)) && [[ -n "$out" && "$out" != *$'\n'* ]]
}
# shellcheck disable=SC2317,SC2329 # run by check
refuses() { bash "$CHECK" "$@" > /dev/null 2>&1; (($? == 2)); }
# shellcheck disable=SC2317,SC2329 # run by check
requires_major_tag() {
  grep -qxF 'run = ["nuc", "sense", "action-refs", "--require", "major-tag"]' "$ROOT/nuc.toml"
}

check "major tags of actions pass" passes \
  "$(repo tags "- uses: actions/checkout@v7" "- uses: actions/cache@v6")"
check "an action of another owner fails" fails \
  "$(repo stranger "- uses: actions/checkout@v7" "- uses: someone/tool@v1")"
check "an action of hivevm passes" passes \
  "$(repo own "- uses: hivevm/nuc-tools@v0")"
check "major tags of actions pass with one line" passes_with_one_line \
  "$(repo line "- uses: actions/checkout@v7" "- uses: actions/cache@v6")"
check "a local action and a container are skipped" passes \
  "$(repo skipped "- uses: ./.github/actions/local" "- uses: docker://alpine:3")"
check "a quoted reference of an allowed owner passes" passes \
  "$(repo quoted "- uses: \"actions/checkout@v7\"" "- uses: 'hivevm/nuc-tools@v0'")"
check "a quoted reference of another owner fails and names it" fails_naming \
  "$(repo quoted-stranger "- uses: \"someone/tool@v1\"")" "'someone'"
check "a reference that starts with '.' but not './' fails" fails \
  "$(repo dotted "- uses: .someone/tool@v1")"
d="$work/bare"; mkdir -p "$d"
check "a root without .github/workflows/ passes with a line that names it" passes_naming \
  "$d" "No .github/workflows/"
check "an argument it does not read exits 2" refuses \
  --root "$(repo extra "- uses: actions/checkout@v7")" --unknown
check "the table of nuc.toml that runs nuc's sensor carries --require major-tag" \
  requires_major_tag

summary "Action references check self-test"
