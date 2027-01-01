#!/usr/bin/env bash
#
# Self-test of scripts/check-build.sh.
#
# The cases run the check against fixture directories with a stub 'cargo' first on PATH. The stub
# writes each command it is given to a log and fails on the step a case names, so the cases decide
# what the check runs, in which order, and where it stops, without building anything:
#
#   - it runs the five steps of OPS-rust-toolchain-gated-by-nuc in their order;
#   - a failing step fails the check, and no later step runs;
#   - without cargo or cargo-deny it skips with a notice outside CI and fails in CI;
#   - an argument it does not read exits 2.
#
# Verifies: OPS-rust-toolchain-gated-by-nuc
#
# Usage:
#     scripts/test-check-build.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/selftest.sh"
CHECK="$ROOT/scripts/check-build.sh"

stub="$work/stub"
mkdir -p "$stub"
cat > "$stub/cargo" <<'EOF'
#!/usr/bin/env bash
echo "$*" >> "$CARGO_LOG"
pwd -P > "$CARGO_LOG.cwd"
[[ -n "${CARGO_FAIL:-}" && "$*" == "$CARGO_FAIL"* ]] && exit 101
[[ -n "${CARGO_NO_DENY:-}" && "$*" == "deny --version" ]] && exit 101
exit 0
EOF
chmod +x "$stub/cargo"
bare="/usr/bin:/bin"

# dir <name> — a fixture directory, printed as its path.
dir() {
  local d="$work/$1"
  mkdir -p "$d"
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

d="$(dir green)"
run "$d"
check "with every step green the check passes" test "$rc" -eq 0
check "the check runs the five steps in their order" test "$log" == "$steps"
check "the check runs in the root --root names" \
  test "$(cat "$d.log.cwd")" == "$(cd "$d" && pwd -P)"

d="$(dir red)"
run "$d" clippy
check "a failing clippy fails the check" test "$rc" -eq 1
check "the check names the step that failed" test -n "$(grep -F 'FAILED at: cargo clippy' <<< "$out")"
check "no step after a failing one runs" test "$log" == "$(head -n 2 <<< "$steps")"

d="$(dir deny)"
run "$d" "deny --locked"
check "a failing cargo-deny fails the check" test "$rc" -eq 1

d="$(dir notool)"
out="$(PATH="$bare" CI=false bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "without cargo the check skips with a notice outside CI" \
  test "$rc" -eq 0 -a -n "$(grep -F 'build skipped' <<< "$out")"
PATH="$bare" CI=true bash "$CHECK" --root "$d" > /dev/null 2>&1; rc=$?
check "without cargo the check fails in CI" test "$rc" -eq 1

d="$(dir nodeny)"
: > "$d.log"
out="$(CARGO_LOG="$d.log" CARGO_NO_DENY=1 PATH="$stub:$bare" CI=false bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "without cargo-deny the check skips with a notice outside CI" \
  test "$rc" -eq 0 -a -n "$(grep -F 'cargo-deny is not installed' <<< "$out")"
CARGO_LOG="$d.log" CARGO_NO_DENY=1 PATH="$stub:$bare" CI=true bash "$CHECK" --root "$d" > /dev/null 2>&1; rc=$?
check "without cargo-deny the check fails in CI" test "$rc" -eq 1

bash "$CHECK" --verbose > /dev/null 2>&1; rc=$?
check "an argument the check does not read exits 2" test "$rc" -eq 2

summary "Build check self-test"
