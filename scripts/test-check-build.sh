#!/usr/bin/env bash
#
# Self-test of scripts/check-build.sh.
#
# The cases run the check against fixture directories with a stub 'cargo' first on PATH. The stub
# writes each command it is given to a log and fails on the step a case names, so the cases decide
# what the check runs, in which order, and where it stops, without building anything:
#
#   - without a Cargo.toml the check passes and runs nothing;
#   - with one it runs the five steps of OPS-rust-toolchain-gated-by-nuc in their order;
#   - a failing step fails the check, and no later step runs;
#   - without cargo or cargo-deny it skips with a notice outside CI and fails in CI;
#   - an argument it does not read exits 2.
#
# Verifies: OPS-rust-toolchain-gated-by-nuc
# Inputs: scripts/check-build.sh scripts/lib/ .agents/lib/
#
# Usage:
#     scripts/test-check-build.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
CHECK="$ROOT/scripts/check-build.sh"

stub="$work/stub"
mkdir -p "$stub"
cat > "$stub/cargo" <<'EOF'
#!/usr/bin/env bash
echo "$*" >> "$CARGO_LOG"
[[ -n "${CARGO_FAIL:-}" && "$*" == "$CARGO_FAIL"* ]] && exit 101
[[ -n "${CARGO_NO_DENY:-}" && "$*" == "deny --version" ]] && exit 101
exit 0
EOF
chmod +x "$stub/cargo"
bare="/usr/bin:/bin"

# dir <name> [workspace] — a fixture directory, with a Cargo.toml when asked, printed as its path.
dir() {
  local d="$work/$1"
  mkdir -p "$d"
  [[ -z "${2:-}" ]] || printf '[workspace]\nmembers = ["crates/*"]\n' > "$d/Cargo.toml"
  echo "$d"
}

# run <dir> [fail prefix] — run the check with the stub; sets out, rc, and log.
run() {
  local file="$1.log"
  : > "$file"
  out="$(CARGO_LOG="$file" CARGO_FAIL="${2:-}" PATH="$stub:$bare" CI=false \
    bash "$CHECK" --root "$1" 2>&1)"; rc=$?
  log="$(grep -v -- '--version' "$file")"
}

steps="fmt --all --check
clippy --workspace --all-targets --locked -- -D warnings
build --workspace --locked
test --workspace --locked
deny --locked check licenses advisories bans sources"

d="$(dir empty)"
run "$d"
check "without a Cargo.toml the check passes" test "$rc" -eq 0
check "without a Cargo.toml the check says there is nothing to run" \
  test -n "$(grep -F 'nothing to run' <<< "$out")"
check "without a Cargo.toml no cargo command runs" test -z "$log"

d="$(dir green workspace)"
run "$d"
check "with every step green the check passes" test "$rc" -eq 0
check "the check runs the five steps in their order" test "$log" == "$steps"

d="$(dir red workspace)"
run "$d" clippy
check "a failing clippy fails the check" test "$rc" -eq 1
check "the check names the step that failed" test -n "$(grep -F 'FAILED at: cargo clippy' <<< "$out")"
check "no step after a failing one runs" test "$log" == "$(head -n 2 <<< "$steps")"

d="$(dir deny workspace)"
run "$d" "deny --locked"
check "a failing cargo-deny fails the check" test "$rc" -eq 1

d="$(dir notool workspace)"
out="$(PATH="$bare" CI=false bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "without cargo the check skips with a notice outside CI" \
  test "$rc" -eq 0 -a -n "$(grep -F 'build skipped' <<< "$out")"
PATH="$bare" CI=true bash "$CHECK" --root "$d" > /dev/null 2>&1; rc=$?
check "without cargo the check fails in CI" test "$rc" -eq 1

d="$(dir nodeny workspace)"
: > "$d.log"
out="$(CARGO_LOG="$d.log" CARGO_NO_DENY=1 PATH="$stub:$bare" CI=false bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "without cargo-deny the check skips with a notice outside CI" \
  test "$rc" -eq 0 -a -n "$(grep -F 'cargo-deny is not installed' <<< "$out")"
CARGO_LOG="$d.log" CARGO_NO_DENY=1 PATH="$stub:$bare" CI=true bash "$CHECK" --root "$d" > /dev/null 2>&1; rc=$?
check "without cargo-deny the check fails in CI" test "$rc" -eq 1

bash "$CHECK" --verbose > /dev/null 2>&1; rc=$?
check "an argument the check does not read exits 2" test "$rc" -eq 2

summary "Build check self-test"
