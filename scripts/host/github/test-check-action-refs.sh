#!/usr/bin/env bash
#
# Self-test of scripts/host/github/check-action-refs.sh.
#
# Each case writes a fixture repository with one workflow and a .github/dependabot.yml, runs the
# check against it, and asserts the exit code: major tags with Dependabot pass; a commit SHA, a
# full version tag, a branch, an action of an owner other than actions or hivevm, and a missing
# Dependabot entry for actions fail.
#
# Verifies: SEC-action-references
# Inputs: scripts/host/github/check-action-refs.sh scripts/host/github/sensor-action-refs.sh scripts/lib/
#
# Usage:
#     scripts/host/github/test-check-action-refs.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../lib/selftest.sh"
CHECK="$ROOT/scripts/host/github/check-action-refs.sh"

# repo <name> <dependabot ecosystem> <uses line...> — a fixture whose one workflow runs the given
# steps and whose Dependabot configuration names the given ecosystem, printed as its path.
repo() {
  local dir="$work/$1" ecosystem="$2"; shift 2
  mkdir -p "$dir/.github/workflows"
  {
    echo "name: Checks"
    echo "on: [pull_request]"
    echo "jobs:"
    echo "  checks:"
    echo "    runs-on: ubuntu-latest"
    echo "    steps:"
    printf '      %s\n' "$@"
    echo "      - run: bash scripts/check-all.sh"
  } > "$dir/.github/workflows/checks.yml"
  {
    echo "version: 2"
    echo "updates:"
    echo "  - package-ecosystem: \"$ecosystem\""
    echo "    directory: \"/\""
    echo "    schedule:"
    echo "      interval: \"weekly\""
  } > "$dir/.github/dependabot.yml"
  echo "$dir"
}

# shellcheck disable=SC2317,SC2329 # run by check
passes() { bash "$CHECK" --root "$1" > /dev/null 2>&1; }
# shellcheck disable=SC2317,SC2329 # run by check
fails() { bash "$CHECK" --root "$1" > /dev/null 2>&1; (($? == 1)); }

SHA=0123456789abcdef0123456789abcdef01234567

check "major tags with Dependabot for actions pass" passes \
  "$(repo tags github-actions "- uses: actions/checkout@v7" "- uses: actions/cache@v6")"
check "a commit SHA fails" fails \
  "$(repo sha github-actions "- uses: actions/checkout@$SHA # v7.0.0")"
check "a full version tag fails" fails \
  "$(repo full github-actions "- uses: actions/cache@v6.1.0")"
check "a branch fails" fails \
  "$(repo branch github-actions "- uses: actions/checkout@main")"
check "an action of another owner fails" fails \
  "$(repo stranger github-actions "- uses: actions/checkout@v7" "- uses: someone/tool@v1")"
check "an action of hivevm passes" passes \
  "$(repo own github-actions "- uses: hivevm/nuc-tools@v0")"
check "major tags without a Dependabot entry for actions fail" fails \
  "$(repo nobot cargo "- uses: actions/checkout@v7")"

summary "Action references check self-test"
