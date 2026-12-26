#!/usr/bin/env bash
#
# Pin check: the tool versions the Dev Container and CI install agree
# (OPS-rust-toolchain-gated-by-nuc, OPS-dev-container-with-nuc, SEC-secret-scan-as-declared-check,
# OPS-mutants-as-declared-sensor).
#
# The versions stand in several places by hand, since the CI job runs no script of its own and
# the Dev Container installs at its creation. This check reads each and fails where two differ:
#
#   rust      the channel of rust-toolchain.toml and the "version" of the Rust Feature in
#             .devcontainer/devcontainer.json;
#   deny      the version of 'cargo install ... cargo-deny --version <v>' in
#             .devcontainer/devcontainer.json and in .github/workflows/checks.yml;
#   mutants   the version of 'cargo install ... cargo-mutants --version <v>' in the same two;
#   gitleaks  the release version and the SHA-256 of the gitleaks archive in
#             .devcontainer/devcontainer.json and in .github/workflows/checks.yml.
#
# A pin it cannot find fails too, since a check that reads nothing passes on anything. Without
# rust-toolchain.toml or without a Dev Container definition, the check has nothing to compare and
# passes with a line that says so.
#
# Usage:
#     .github/scripts/check-pins.sh [--root <dir>]
# Exit code 0 when every pin agrees, 1 otherwise, and 2 on an argument it does not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/root.sh"
usage=".github/scripts/check-pins.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

if [[ ! -f rust-toolchain.toml || ! -f .devcontainer/devcontainer.json ]]; then
  echo "No rust-toolchain.toml or no Dev Container definition — the pin check has nothing to compare."
  exit 0
fi

container=.devcontainer/devcontainer.json
workflow=.github/workflows/checks.yml
errors=0

# fail <message> — count one finding.
fail() { echo "Pin check: $1" >&2; errors=$((errors + 1)); }

# first <pattern> <file> — the first match of an extended regex's group 1 in the file, or nothing.
first() { [[ -f "$2" ]] && sed -nE "s/$1/\\1/p" "$2" | head -n 1; }

# same <what> <a-name> <a-value> <b-name> <b-value> — fail when a value is missing or the two differ.
same() {
  if [[ -z "$3" ]]; then fail "$1: no pin found in $2"; return; fi
  if [[ -z "$5" ]]; then fail "$1: no pin found in $4"; return; fi
  [[ "$3" == "$5" ]] || fail "$1: $2 pins $3, $4 pins $5"
}

toolchain="$(first '^[[:space:]]*channel[[:space:]]*=[[:space:]]*"([^"]+)".*' rust-toolchain.toml)"
feature=""
[[ -f "$container" ]] && feature="$(sed -n '/features\/rust:1"/,/}/p' "$container" \
  | sed -nE 's/^[[:space:]]*"version"[[:space:]]*:[[:space:]]*"([^"]+)".*/\1/p' | head -n 1)"
same "Rust" rust-toolchain.toml "$toolchain" "the Rust Feature of $container" "$feature"

deny_re='.*cargo install --locked cargo-deny --version ([0-9][0-9.]*).*'
same "cargo-deny" "$container" "$(first "$deny_re" "$container")" \
  "$workflow" "$(first "$deny_re" "$workflow")"

mutants_re='.*cargo install --locked cargo-mutants --version ([0-9][0-9.]*).*'
same "cargo-mutants" "$container" "$(first "$mutants_re" "$container")" \
  "$workflow" "$(first "$mutants_re" "$workflow")"

version_re='.*gitleaks\/releases\/download\/v([0-9][0-9.]*)\/.*'
same "gitleaks version" "$container" "$(first "$version_re" "$container")" \
  "$workflow" "$(first "$version_re" "$workflow")"
sum_re='.*([0-9a-f]{64}) .*'
same "gitleaks checksum" "$container" "$(first "$sum_re" "$container")" \
  "$workflow" "$(first "$sum_re" "$workflow")"

if ((errors)); then
  echo "Pin check FAILED ($errors finding(s))." >&2
  exit 1
fi
echo "Pin check passed: Rust $toolchain, cargo-deny, cargo-mutants, and gitleaks agree between the Dev Container and CI."
