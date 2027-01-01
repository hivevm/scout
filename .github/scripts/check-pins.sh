#!/usr/bin/env bash
#
# Pin check: the tool versions the Dev Container and CI install agree
# (OPS-rust-toolchain-gated-by-nuc, OPS-dev-container-with-nuc, SEC-secret-scan-as-declared-check,
# OPS-mutants-as-declared-sensor), and ShellCheck, which no ADR decides.
#
# The versions stand in several places by hand, since the CI job runs no script of its own and
# the Dev Container installs at its creation. This check reads each and fails where two differ:
#
#   rust      the channel of rust-toolchain.toml and the "version" of the Rust Feature in
#             .devcontainer/devcontainer.json;
#   deny      the version of 'cargo install ... cargo-deny --version <v>' in
#             .devcontainer/devcontainer.json and in .github/workflows/checks.yml;
#   mutants   the version of 'cargo install ... cargo-mutants --version <v>' in the same two;
#   cache     the versions 'deny-<v>' and 'mutants-<v>' in each 'key: cargo-' line and in each
#             line of each 'restore-keys: |' block of .github/workflows/checks.yml, each against
#             the version its install line there pins. The cache is restored before the install,
#             and the install skips a tool the cache brought, so a stale key keeps the old binary;
#   gitleaks  the release version and the SHA-256 of the gitleaks archive in
#             .devcontainer/devcontainer.json and in .github/workflows/checks.yml, the SHA-256
#             read in the "gitleaks" entry of the one and the gitleaks step of the other;
#   ShellCheck the release version and the SHA-256 of the ShellCheck archive in the same two, the
#             SHA-256 read in the "shellcheck" entry of the one and the step "Install ShellCheck"
#             of the other. Neither side takes ShellCheck from a package of its image.
#
# A pin it cannot find fails too, since a check that reads nothing passes on anything. Without
# rust-toolchain.toml or without a Dev Container definition, the check has nothing to compare and
# passes with a line that says so.
#
# Usage:
#     .github/scripts/check-pins.sh [--root <dir>]
# Exit code 0 when every pin agrees, 1 otherwise, and 2 on an argument it does not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../scripts/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../scripts/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=../../scripts/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../scripts/lib/root.sh"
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

# within <address> <pattern> <file> — as first, among the lines a sed address selects.
within() { [[ -f "$3" ]] && sed -n "$1p" "$3" | sed -nE "s/$2/\\1/p" | head -n 1; }

# same <what> <a-name> <a-value> <b-name> <b-value> — fail when a value is missing or the two
# differ.
same() {
  if [[ -z "$3" ]]; then fail "$1: no pin found in $2"; return; fi
  if [[ -z "$5" ]]; then fail "$1: no pin found in $4"; return; fi
  [[ "$3" == "$5" ]] || fail "$1: $2 pins $3, $4 pins $5"
}

toolchain="$(first '^[[:space:]]*channel[[:space:]]*=[[:space:]]*"([^"]+)".*' rust-toolchain.toml)"
feature="$(within '/features\/rust:1"/,/}/' \
  '^[[:space:]]*"version"[[:space:]]*:[[:space:]]*"([^"]+)".*' "$container")"
same "Rust" rust-toolchain.toml "$toolchain" "the Rust Feature of $container" "$feature"

deny_re='.*cargo install --locked cargo-deny --version ([0-9][0-9.]*).*'
same "cargo-deny" "$container" "$(first "$deny_re" "$container")" \
  "$workflow" "$(first "$deny_re" "$workflow")"

mutants_re='.*cargo install --locked cargo-mutants --version ([0-9][0-9.]*).*'
same "cargo-mutants" "$container" "$(first "$mutants_re" "$container")" \
  "$workflow" "$(first "$mutants_re" "$workflow")"

# Each key of a cargo cache, and each line of each block under 'restore-keys: |', the lines
# indented deeper than 'restore-keys:'. A blank line stays within the block, as in YAML.
cache_keys=()
restore_keys=()
[[ -f "$workflow" ]] && mapfile -t cache_keys < <(
  sed -nE 's/^[[:space:]]*key:[[:space:]]*(cargo-.*)/\1/p' "$workflow")
((${#cache_keys[@]})) || fail "the cargo cache: no key found in $workflow"
[[ -f "$workflow" ]] && mapfile -t restore_keys < <(awk '
  in_block && !NF { next }
  in_block && match($0, /^ */) && RLENGTH > indent { sub(/^ */, ""); print; next }
  { in_block = 0 }
  /^ *restore-keys: *\| *$/ { match($0, /^ */); indent = RLENGTH; in_block = 1 }
' "$workflow")
((${#restore_keys[@]})) || fail "the cargo cache: no restore-keys found in $workflow"

# cached <tool> <key name> <key> <install version> — fail when the key names no version of the
# tool or another one than its install line in CI pins.
cached() {
  same "cargo-$1" "$2 of $workflow" "$(sed -nE "s/.*-$1-([0-9][0-9.]*).*/\\1/p" <<< "$3")" \
    "the install line of $workflow" "$4"
}
for tool in deny mutants; do
  re="${tool}_re"
  installed="$(first "${!re}" "$workflow")"
  for key in "${cache_keys[@]}"; do cached "$tool" "the cache key" "$key" "$installed"; done
  for key in "${restore_keys[@]}"; do cached "$tool" "the restore-keys" "$key" "$installed"; done
done

version_re='.*gitleaks\/releases\/download\/v([0-9][0-9.]*)\/.*'
same "gitleaks version" "$container" "$(first "$version_re" "$container")" \
  "$workflow" "$(first "$version_re" "$workflow")"
sum_re='.*([0-9a-f]{64}) .*'
same "gitleaks checksum" \
  "$container" "$(within '/^[[:space:]]*"gitleaks":/' "$sum_re" "$container")" \
  "$workflow" "$(within '/- name: Install gitleaks/,/- name:/' "$sum_re" "$workflow")"

version_re='.*koalaman\/shellcheck\/releases\/download\/v([0-9][0-9.]*)\/.*'
same "ShellCheck version" "$container" "$(first "$version_re" "$container")" \
  "$workflow" "$(first "$version_re" "$workflow")"
same "ShellCheck checksum" \
  "$container" "$(within '/^[[:space:]]*"shellcheck":/' "$sum_re" "$container")" \
  "$workflow" "$(within '/- name: Install ShellCheck/,/- name:/' "$sum_re" "$workflow")"

if ((errors)); then
  echo "Pin check FAILED ($errors finding(s))." >&2
  exit 1
fi
echo "Pin check passed: Rust $toolchain, cargo-deny, cargo-mutants, gitleaks, and ShellCheck" \
  "agree between the Dev Container and CI."
