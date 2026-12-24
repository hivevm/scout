#!/usr/bin/env bash
#
# Self-test of scripts/sensor-mutants.sh.
#
# Each case builds a throwaway git repository under a temporary directory: a Cargo workspace with
# one crate under crates/, committed and tagged 'base', and one change in the working tree. Then
# it runs the sensor against the base and asserts its exit code and the lines the reviewer reads.
#
#   - The cases that decide what the sensor does around cargo-mutants run with a stub 'cargo'
#     first on PATH, which logs each command and, for 'cargo mutants', writes the outcome files
#     the case names: a change without Rust source under crates/ runs no cargo-mutants and says
#     so; it runs cargo-mutants in CI or with --by-hand only; without cargo-mutants it skips; an
#     error of cargo-mutants is reported; a change that holds no mutant has nothing to mutate; each
#     outcome is counted; and every one of them exits 0.
#   - The bound: a stub 'timeout' first on PATH logs the bound it is given and hands the run to
#     the real one. cargo-mutants runs under the bound of MUTANTS_BOUND_SECONDS, or under the
#     default, which leaves the rest of the CI job ten minutes of its timeout-minutes where the
#     workflow of GitHub's adapter stands; a run the bound ends, a stub that hangs after it wrote
#     two outcomes, is reported by a line that names the bound and the counts written so far,
#     lists the survivors so far, and exits 0; a run the bound ends before cargo-mutants wrote an
#     outcome file names the bound too; a bound that is no whole number of seconds above zero,
#     an empty one included, is named, the default taken, and the run goes on (exit 0).
#   - Two cases run the real cargo-mutants on a fixture crate: one whose change adds a branch no
#     test reaches asserts the one survivor by its file and line, and one whose change only adds
#     a test holds no mutant. Without cargo-mutants they skip with a notice outside CI and fail in
#     CI (CI=true), where the job installs it.
#
# Verifies: OPS-mutants-on-the-diff NUC-checks-are-bash
# Inputs: scripts/sensor-mutants.sh scripts/lib/ rust-toolchain.toml .devcontainer/devcontainer.json .github/workflows/checks.yml
#
# Usage:
#     scripts/test-sensor-mutants.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/selftest.sh"
SENSOR="$ROOT/scripts/sensor-mutants.sh"

# The stub: 'cargo mutants --version' fails where STUB_MISSING is set; 'cargo mutants --in-diff
# <diff> --output <dir>' copies the diff it was given to STUB_DIFF, writes the outcome files of
# STUB_OUTCOMES, '<outcome>=<line>' a line, under <dir>/mutants.out, and exits STUB_RC, or, where
# STUB_HANG is set, hangs and exits 1, as cargo-mutants exits where a signal interrupts it. The
# stub 'timeout' logs its arguments and hands them to the real one, STUB_TIMEOUT.
stub="$work/stub"
mkdir -p "$stub"
STUB_TIMEOUT="$(command -v timeout)"
export STUB_TIMEOUT
cat > "$stub/timeout" <<'EOF'
#!/usr/bin/env bash
echo "timeout $*" >> "$STUB_LOG"
exec "$STUB_TIMEOUT" "$@"
EOF
chmod +x "$stub/timeout"
cat > "$stub/cargo" <<'EOF'
#!/usr/bin/env bash
echo "$*" >> "$STUB_LOG"
[[ "$1" == mutants ]] || exit 0
if [[ "$2" == --version ]]; then [[ -z "${STUB_MISSING:-}" ]]; exit; fi
[[ "$2" == --in-diff && "$4" == --output ]] || exit 1
cp "$3" "$STUB_DIFF"
if [[ -z "${STUB_NO_FILES:-}" ]]; then
  mkdir -p "$5/mutants.out"
  for o in caught missed timeout unviable; do : > "$5/mutants.out/$o.txt"; done
  while IFS='=' read -r o line; do
    [[ -n "$o" ]] && echo "$line" >> "$5/mutants.out/$o.txt"
  done <<< "${STUB_OUTCOMES:-}"
fi
echo "stub cargo-mutants output"
[[ -n "${STUB_HANG:-}" ]] && { sleep 60; exit 1; }
exit "${STUB_RC:-0}"
EOF
chmod +x "$stub/cargo"

# commit <dir> <message> — stage everything and commit with a fixed identity.
commit() {
  fixture "$1"
  git -C "${1:?}" add -A
  git -C "${1:?}" -c user.name=fixture -c user.email=fixture@example.invalid commit -q -m "$2"
}

# The crate of the base: one function and the test that decides it.
BASE_LIB='pub fn one() -> u8 {
    1
}

#[test]
fn one_is_one() {
    assert_eq!(one(), 1);
}'

# The change the real case adds: a match whose arm for an absent limit no test reaches. Its
# mutants are the two return values, the three replacements of '>', all caught, and the deletion
# of '!', which survives.
CHANGED_LIB='pub fn one() -> u8 {
    1
}

/// Whether the reading is above the limit, and without one whether the reading may pass.
pub fn above(reading: u8, limit: Option<u8>, strict: bool) -> bool {
    match limit {
        Some(l) => reading > l,
        None => !strict,
    }
}

#[test]
fn one_is_one() {
    assert_eq!(one(), 1);
}

#[test]
fn above_the_limit() {
    assert!(above(5, Some(3), true));
    assert!(!above(3, Some(3), true));
    assert!(!above(2, Some(3), true));
}'

# repo <name> — a workspace with the crate crates/fix, committed and tagged 'base', printed as its
# path. It carries this repository's rust-toolchain.toml, so the real case builds with the pinned
# toolchain.
repo() {
  local dir="$work/$1"
  mkdir -p "$dir/crates/fix/src"
  git -C "${dir:?}" init -q -b main
  cp "$ROOT/rust-toolchain.toml" "$dir/"
  printf '[workspace]\nmembers = ["crates/*"]\nresolver = "2"\n' > "$dir/Cargo.toml"
  printf '[package]\nname = "fix"\nversion = "0.1.0"\nedition = "2021"\n' > "$dir/crates/fix/Cargo.toml"
  printf '%s\n' "$BASE_LIB" > "$dir/crates/fix/src/lib.rs"
  printf '/target/\nCargo.lock\n' > "$dir/.gitignore"
  commit "$dir" "base"
  git -C "${dir:?}" tag base
  echo "$dir"
}

# sense <dir> [base] [env...] — run the sensor with the stub first on PATH and the options of
# opts; sets out, rc, and log, the cargo commands it ran.
sense() {
  local dir="$1" base="${2-base}"
  shift 2
  fixture "$dir"
  : > "$dir.log"
  out="$(env STUB_LOG="$dir.log" STUB_DIFF="$dir.diff" PATH="$stub:$PATH" "$@" \
    bash "$SENSOR" --root "$dir" "${opts[@]}" ${base:+"$base"} 2>&1)"; rc=$?
  log="$(cat "$dir.log")"
}

# says <name> <needle> — the output holds the needle.
says() { check "$1" output_holds "$out" "$2"; }

opts=(--by-hand)

# --- the stub: what the sensor does around cargo-mutants --------------------------------------

d="$(repo docs)"
echo "notes" > "$d/README.md"
mkdir -p "$d/tools"; echo "fn main() {}" > "$d/tools/build.rs"; git -C "$d" add -A
echo 'description = "x"' >> "$d/crates/fix/Cargo.toml"
sense "$d" base
check "a change without Rust source under crates/ exits 0" test "$rc" -eq 0
says "a change without Rust source under crates/ says so" "alters no Rust source under crates/"
check "a change without Rust source under crates/ runs no cargo-mutants" test -z "$log"

d="$(repo committed)"
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
commit "$d" "change"
sense "$d" HEAD
check "a clean tree read against its own head exits 0" test "$rc" -eq 0
says "a clean tree read against its own head has nothing to mutate" "alters no Rust source under crates/"
check "a clean tree read against its own head runs no cargo-mutants" test -z "$log"

d="$(repo missing)"
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
sense "$d" base STUB_MISSING=1
check "without cargo-mutants the sensor exits 0" test "$rc" -eq 0
says "without cargo-mutants the sensor says it skipped" "cargo-mutants is not installed — skipped"

d="$(repo error)"
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
sense "$d" base STUB_RC=4 STUB_NO_FILES=1
check "a cargo-mutants that cannot run exits 0" test "$rc" -eq 0
says "a cargo-mutants that cannot run is named with its exit code" "could not test the change (exit 4)"
says "a cargo-mutants that cannot run shows its last lines" "stub cargo-mutants output"

d="$(repo no-mutant)"
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
sense "$d" base STUB_RC=0 STUB_NO_FILES=1
check "a change that holds no mutant exits 0" test "$rc" -eq 0
says "a change that holds no mutant says there is nothing to mutate" "hold no mutant — nothing to mutate"
check "a change that holds no mutant is no failure of cargo-mutants" test -z "$(grep -F 'could not test' <<< "$out")"

d="$(repo counts)"
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
echo "// a line outside the workspace's crates" > "$d/build.rs"; git -C "$d" add build.rs
sense "$d" base STUB_RC=3 STUB_OUTCOMES="caught=crates/fix/src/lib.rs:7:5: replace above -> bool with true
caught=crates/fix/src/lib.rs:8:28: replace > with == in above
missed=crates/fix/src/lib.rs:9:17: delete ! in above
missed=crates/fix/src/lib.rs:8:28: replace > with >= in above
timeout=crates/fix/src/lib.rs:7:5: replace above -> bool with false
unviable=crates/fix/src/lib.rs:1:5: replace one -> u8 with Default::default()"
check "survivors and a timeout exit 0" test "$rc" -eq 0
says "each outcome is counted" "6 tested: 2 caught, 2 survived, 1 timed out, 1 unviable"
says "each survivor is listed by file, line, and replacement" "survived: crates/fix/src/lib.rs:9:17: delete ! in above"
says "the second survivor is listed too" "survived: crates/fix/src/lib.rs:8:28: replace > with >= in above"
says "a timeout is listed" "timed out: crates/fix/src/lib.rs:7:5: replace above -> bool with false"
check "cargo-mutants is given the diff of the crates' Rust source" grep -q '^+++ b/crates/fix/src/lib.rs' "$d.diff"
check "the diff leaves out Rust source outside crates/" test -z "$(grep -F 'build.rs' "$d.diff")"
check "cargo-mutants runs the tests of the whole workspace on each mutant, since a crate's tests may live in another" \
  output_holds "$log" "--test-workspace=true"
check "the run leaves the tree as it was" test "$(git -C "$d" status --porcelain)" == "A  build.rs
 M crates/fix/src/lib.rs"

d="$(repo clean)"
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
sense "$d" base STUB_OUTCOMES="caught=crates/fix/src/lib.rs:7:5: replace above -> bool with true"
check "a change whose mutants are all caught exits 0" test "$rc" -eq 0
says "a change whose mutants are all caught counts them" "1 tested: 1 caught, 0 survived, 0 timed out, 0 unviable."
check "a change whose mutants are all caught lists no survivor" test -z "$(grep -F 'survived:' <<< "$out")"

# --- the bound --------------------------------------------------------------------------------

d="$(repo bound)"
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
sense "$d" base
default="$(sed -n 's/^timeout .* \([0-9][0-9]*\) cargo mutants .*/\1/p' <<< "$log")"
check "cargo-mutants runs under a bound by default" test -n "$default"
# The CI job of GitHub's adapter; a project on another host has none, and its bound fits no job.
workflow="$ROOT/.github/workflows/checks.yml"
if [[ -f "$workflow" ]]; then
  minutes="$(sed -n 's/^ *timeout-minutes: *\([0-9][0-9]*\) *$/\1/p' "$workflow" | head -n 1)"
  check "the default bound leaves the rest of the CI job ten minutes of its timeout-minutes" \
    test -n "$minutes" -a "${default:-0}" -gt 0 -a "$((${default:-0} + 600))" -le "$((${minutes:-0} * 60))"
fi
sense "$d" base MUTANTS_BOUND_SECONDS=300
check "MUTANTS_BOUND_SECONDS sets the bound" grep -qE '^timeout .* 300 cargo mutants ' <<< "$log"
sense "$d" base MUTANTS_BOUND_SECONDS=1 STUB_HANG=1 STUB_OUTCOMES="caught=crates/fix/src/lib.rs:7:5: replace above -> bool with true
missed=crates/fix/src/lib.rs:9:17: delete ! in above"
check "a run the bound ends exits 0" test "$rc" -eq 0
says "a run the bound ends names the bound" "the bound of 1 s (MUTANTS_BOUND_SECONDS) ended the run"
says "a run the bound ends counts what cargo-mutants wrote so far" "so far 2 tested: 1 caught, 1 survived, 0 timed out, 0 unviable"
says "a run the bound ends lists the survivors so far" "survived: crates/fix/src/lib.rs:9:17: delete ! in above"
check "a run the bound ends is no failure of cargo-mutants" test -z "$(grep -F 'could not test' <<< "$out")"
sense "$d" base MUTANTS_BOUND_SECONDS=1 STUB_HANG=1 STUB_NO_FILES=1
check "a run the bound ends before an outcome file exits 0" test "$rc" -eq 0
says "a run the bound ends before an outcome file names the bound" \
  "the bound of 1 s (MUTANTS_BOUND_SECONDS) ended the run before cargo-mutants wrote an outcome"
for bad in '' 0 abc 1.5 -3; do
  sense "$d" base MUTANTS_BOUND_SECONDS="$bad"
  check "a bound of '$bad' exits 0" test "$rc" -eq 0
  says "a bound of '$bad' is named and the default taken" \
    "MUTANTS_BOUND_SECONDS '$bad' is no whole number of seconds above zero — the default of 1200 s"
  check "a bound of '$bad' still runs cargo-mutants" test -n "$log"
done

d="$(repo outside-ci)"
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
opts=()
sense "$d" base CI=false
check "outside CI and without --by-hand the sensor exits 0" test "$rc" -eq 0
says "outside CI and without --by-hand the sensor says it does not run here" "runs in CI and by hand, not in this run"
check "outside CI and without --by-hand no cargo-mutants runs" test -z "$log"
sense "$d" base CI=true STUB_OUTCOMES="missed=crates/fix/src/lib.rs:9:17: delete ! in above"
check "in CI without --by-hand the sensor exits 0" test "$rc" -eq 0
says "in CI without --by-hand the sensor runs cargo-mutants" "survived: crates/fix/src/lib.rs:9:17: delete ! in above"
opts=(--by-hand)

d="$(repo args)"
fixture "$d"
bash "$SENSOR" --root "$d" --unknown > /dev/null 2>&1
check "an argument it does not read exits 2" test "$?" -eq 2
bash "$SENSOR" --root "$d" --by-hand base extra > /dev/null 2>&1
check "a second positional argument exits 2" test "$?" -eq 2
bash "$SENSOR" --root "$d" --by-hand no-such-ref > /dev/null 2>&1
check "a base that does not resolve exits 2" test "$?" -eq 2

# --- the real cargo-mutants on a fixture crate -------------------------------------------------

if ! cargo mutants --version > /dev/null 2>&1; then
  if [[ "${CI:-}" == "true" ]]; then
    check "cargo-mutants is installed in CI" false
  else
    echo "cargo-mutants is not installed — the case on a fixture crate skipped (CI runs it)."
  fi
else
  d="$(repo real)"
  printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
  out="$(bash "$SENSOR" --root "$d" --by-hand base 2>&1)"; rc=$?
  check "a branch no test reaches exits 0" test "$rc" -eq 0
  says "a branch no test reaches is the one survivor" "6 tested: 5 caught, 1 survived, 0 timed out, 0 unviable"
  says "the survivor is named by its file and line" "survived: crates/fix/src/lib.rs:9:17: delete ! in above"
  check "the real run leaves the tree as it was" test "$(git -C "$d" status --porcelain)" == " M crates/fix/src/lib.rs"

  d="$(repo real-test-only)"
  printf '%s\n' "$BASE_LIB" '' '#[test]' 'fn one_is_not_two() {' '    assert_ne!(one(), 2);' '}' \
    > "$d/crates/fix/src/lib.rs"
  out="$(bash "$SENSOR" --root "$d" --by-hand base 2>&1)"; rc=$?
  check "a change that only adds a test exits 0" test "$rc" -eq 0
  says "a change that only adds a test holds no mutant" "hold no mutant — nothing to mutate"
fi

summary "Mutants sensor self-test"
