#!/usr/bin/env bash
#
# Build, test, and lint of the Rust workspace (OPS-rust-toolchain-gated-by-nuc).
#
# Runs, in this order, and stops at the first that fails:
#
#   1. cargo fmt --all --check
#   2. cargo clippy --workspace --all-targets --locked -- -D warnings
#   3. cargo build --workspace --locked
#   4. cargo test --workspace --locked
#   5. cargo deny --locked check licenses advisories bans sources
#
# Until the root holds a Cargo.toml there is nothing to build, and the check passes with a line
# that says so. Without cargo or cargo-deny on PATH the check skips with a notice outside CI; in
# a CI run (CI=true) a missing tool is an error, never a silent skip, as the secret scan does.
# Cargo writes only under target/, which no other check reads.
#
# Usage:
#     scripts/check-build.sh [--root <dir>]
# Exit code 0 when every step passes or nothing is to build, 1 otherwise, and 2 on an argument it
# does not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/check-build.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

if [[ ! -f Cargo.toml ]]; then
  echo "No Cargo.toml at the root yet — the build has nothing to run."
  exit 0
fi

# missing <tool> — the notice outside CI, the error in CI.
missing() {
  if [[ "${CI:-}" == "true" ]]; then
    echo "$1 is not installed — the build cannot run in CI." >&2
    exit 1
  fi
  echo "$1 is not installed — the build skipped (CI enforces it)."
  exit 0
}

command -v cargo > /dev/null 2>&1 || missing cargo
cargo deny --version > /dev/null 2>&1 || missing cargo-deny

steps=(
  "cargo fmt --all --check"
  "cargo clippy --workspace --all-targets --locked -- -D warnings"
  "cargo build --workspace --locked"
  "cargo test --workspace --locked"
  "cargo deny --locked check licenses advisories bans sources"
)
for step in "${steps[@]}"; do
  echo "==> $step"
  # shellcheck disable=SC2086 # each step is split into its words on purpose
  if ! $step 2>&1; then
    echo "Build FAILED at: $step" >&2
    exit 1
  fi
done
echo "Build, tests, lints, and dependency checks passed."
