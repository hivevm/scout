#!/usr/bin/env bash
#
# Self-test of scripts/report-mutants.sh.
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
#   - The report file: where MUTANTS_REPORT_FILE names one, the sensor appends to it the counts,
#     each survivor and timeout in a code span, and the line of the bound, or the one line that
#     says why it tested nothing, and its output stays as it is without the file; unset or empty,
#     it writes none; a file it cannot write is named, and the run goes on (exit 0). It writes the
#     file only where MUTANTS_REPORT_ROOT names the top level of the tree it reads, by another path
#     too; where the root names another tree, a directory inside it, or nothing, it writes none and
#     its output stays as it is. The env of the step of the host's workflow that runs nuc gate
#     sets the file to one in the runner's temporary directory and the root to the job's
#     workspace, and the step after it appends that file, where it exists, to the
#     host's summary file whether the gate step passed or failed; no script under scripts/
#     outside a host's adapter names that file's variable; each is seen to fail on a copy that
#     breaks it.
#   - Two cases run the real cargo-mutants on a fixture crate: one whose change adds a branch no
#     test reaches asserts the one survivor by its file and line, and one whose change only adds
#     a test holds no mutant. Without cargo-mutants they skip with a notice outside CI and fail in
#     CI (CI=true), where the job installs it.
#
# Verifies: OPS-mutants-on-the-diff NUC-checks-run-by-nuc
# Inputs: scripts/report-mutants.sh scripts/lib/ .agents/lib/ rust-toolchain.toml .devcontainer/devcontainer.json .github/workflows/checks.yml
#
# Usage:
#     scripts/test-report-mutants.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/selftest.sh"
SENSOR="$ROOT/scripts/report-mutants.sh"
# CI sets MUTANTS_REPORT_FILE to a file its job summary reads and MUTANTS_REPORT_ROOT to its work
# tree; a case of this self-test names its own file and root, so that no fixture's report reaches
# the summary. The gate step of CI sets BASE too, which the sensor reads where no base is given;
# a case of this self-test sets it where it asserts that.
unset MUTANTS_REPORT_FILE MUTANTS_REPORT_ROOT BASE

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
# opts and with MUTANTS_REPORT_ROOT naming <dir>, which an env of the case overrides; sets out, rc,
# and log, the cargo commands it ran, and report, the file <dir>.report as the run left it, which a
# case names by MUTANTS_REPORT_FILE="$d.report".
sense() {
  local dir="$1" base="${2-base}"
  shift 2
  fixture "$dir"
  : > "$dir.log"
  rm -f "$dir.report"
  out="$(env STUB_LOG="$dir.log" STUB_DIFF="$dir.diff" PATH="$stub:$PATH" MUTANTS_REPORT_ROOT="$dir" \
    "$@" bash "$SENSOR" --root "$dir" "${opts[@]}" ${base:+"$base"} 2>&1)"; rc=$?
  log="$(cat "$dir.log")"
  report="$(cat "$dir.report" 2> /dev/null)"
}

# says <name> <needle> — the output holds the needle.
says() { check "$1" output_holds "$out" "$2"; }

# reports <name> <needle> — the report file holds the needle.
reports() { check "$1" output_holds "$report" "$2"; }

# one_line <name> — the report file of the case's repository holds exactly one line.
one_line() { check "$1" test -n "$report" -a "$(wc -l 2> /dev/null < "$d.report")" == 1; }

opts=(--by-hand)

# --- the stub: what the sensor does around cargo-mutants --------------------------------------

d="$(repo docs)"
echo "notes" > "$d/README.md"
mkdir -p "$d/tools"; echo "fn main() {}" > "$d/tools/build.rs"; git -C "$d" add -A
echo 'description = "x"' >> "$d/crates/fix/Cargo.toml"
sense "$d" base MUTANTS_REPORT_FILE="$d.report"
check "a change without Rust source under crates/ exits 0" test "$rc" -eq 0
says "a change without Rust source under crates/ says so" "alters no Rust source under crates/"
check "a change without Rust source under crates/ runs no cargo-mutants" test -z "$log"
reports "a change without Rust source under crates/ says so in the report file" \
  "alters no Rust source under crates/"
one_line "a change without Rust source under crates/ says so in one line of the report file"

d="$(repo committed)"
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
commit "$d" "change"
sense "$d" HEAD
check "a clean tree read against its own head exits 0" test "$rc" -eq 0
says "a clean tree read against its own head has nothing to mutate" "alters no Rust source under crates/"
check "a clean tree read against its own head runs no cargo-mutants" test -z "$log"
sense "$d" "" BASE=base STUB_RC=0 STUB_NO_FILES=1
check "without a base given, the base BASE names is read" test -n "$log"
check "without a base given, the base BASE names is read and exits 0" test "$rc" -eq 0
sense "$d" HEAD BASE=base
check "a base given wins over the one BASE names" \
  output_holds "$out" "alters no Rust source under crates/"
sense "$d" "" BASE=
check "an empty BASE counts as none, and the merge base with main is read" \
  output_holds "$out" "alters no Rust source under crates/"

d="$(repo no-main)"
git -C "$d" branch -q -m other
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
sense "$d" "" MUTANTS_REPORT_FILE="$d.report"
check "a branch without a base and without main exits 0" test "$rc" -eq 0
reports "a branch without a base and without main says so in the report file" "nothing to compare"
one_line "a branch without a base and without main says so in one line of the report file"
check "a branch without a base and without main runs no cargo-mutants" test -z "$log"

d="$(repo missing)"
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
sense "$d" base STUB_MISSING=1
check "without cargo-mutants the sensor exits 0" test "$rc" -eq 0
says "without cargo-mutants the sensor says it skipped" "cargo-mutants is not installed — skipped"

d="$(repo error)"
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
sense "$d" base STUB_RC=4 STUB_NO_FILES=1 MUTANTS_REPORT_FILE="$d.report"
check "a cargo-mutants that cannot run exits 0" test "$rc" -eq 0
says "a cargo-mutants that cannot run is named with its exit code" "could not test the change (exit 4)"
says "a cargo-mutants that cannot run shows its last lines" "stub cargo-mutants output"
reports "a cargo-mutants that cannot run is named in the report file" "could not test the change (exit 4)"
reports "a cargo-mutants that cannot run shows its last lines in the report file" "stub cargo-mutants output"

d="$(repo no-mutant)"
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
sense "$d" base STUB_RC=0 STUB_NO_FILES=1 MUTANTS_REPORT_FILE="$d.report"
check "a change that holds no mutant exits 0" test "$rc" -eq 0
reports "a change that holds no mutant says so in the report file" "hold no mutant — nothing to mutate"
one_line "a change that holds no mutant says so in one line of the report file"
says "a change that holds no mutant says there is nothing to mutate" "hold no mutant — nothing to mutate"
check "a change that holds no mutant is no failure of cargo-mutants" test -z "$(grep -F 'could not test' <<< "$out")"

d="$(repo counts)"
printf '%s\n' "$CHANGED_LIB" > "$d/crates/fix/src/lib.rs"
echo "// a line outside the workspace's crates" > "$d/build.rs"; git -C "$d" add build.rs
outcomes="caught=crates/fix/src/lib.rs:7:5: replace above -> bool with true
caught=crates/fix/src/lib.rs:8:28: replace > with == in above
missed=crates/fix/src/lib.rs:9:17: delete ! in above
missed=crates/fix/src/lib.rs:8:28: replace > with >= in above
timeout=crates/fix/src/lib.rs:7:5: replace above -> bool with false
unviable=crates/fix/src/lib.rs:1:5: replace one -> u8 with Default::default()"
sense "$d" base STUB_RC=3 STUB_OUTCOMES="$outcomes"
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
check "without MUTANTS_REPORT_FILE the sensor writes no report file" test ! -e "$d.report"
# The same run with a report file, with an empty name, and with one that cannot be written.
unset_out="$out"
sense "$d" base STUB_RC=3 STUB_OUTCOMES="$outcomes" MUTANTS_REPORT_FILE="$d.report"
check "a run with a report file exits 0" test "$rc" -eq 0
check "a report file leaves the output as it is without one" test "$out" == "$unset_out"
reports "the report file counts each outcome" "6 tested: 2 caught, 2 survived, 1 timed out, 1 unviable"
reports "the report file lists each survivor by file, line, and replacement" \
  "survived: \`crates/fix/src/lib.rs:9:17: delete ! in above\`"
reports "the report file lists the second survivor too" \
  "survived: \`crates/fix/src/lib.rs:8:28: replace > with >= in above\`"
reports "the report file lists a timeout" \
  "timed out: \`crates/fix/src/lib.rs:7:5: replace above -> bool with false\`"
check "the run with a report file leaves the tree as it was" \
  test "$(git -C "$d" status --porcelain)" == "A  build.rs
 M crates/fix/src/lib.rs"
echo "a line written before the sensor" > "$d.report"
env STUB_LOG="$d.log" STUB_DIFF="$d.diff" PATH="$stub:$PATH" STUB_RC=3 STUB_OUTCOMES="$outcomes" \
  MUTANTS_REPORT_FILE="$d.report" MUTANTS_REPORT_ROOT="$d" \
  bash "$SENSOR" --root "$d" --by-hand base > /dev/null 2>&1
check "the report is appended to what the file held" \
  test "$(head -n 1 "$d.report")" == "a line written before the sensor" -a "$(wc -l < "$d.report")" -gt 1
sense "$d" base STUB_RC=3 STUB_OUTCOMES="$outcomes" MUTANTS_REPORT_FILE=
check "an empty MUTANTS_REPORT_FILE exits 0" test "$rc" -eq 0
check "an empty MUTANTS_REPORT_FILE leaves the output as it is without one" test "$out" == "$unset_out"
sense "$d" base STUB_RC=3 STUB_OUTCOMES="$outcomes" MUTANTS_REPORT_FILE="$d.no-such-dir/report"
check "a report file that cannot be written exits 0" test "$rc" -eq 0
says "a report file that cannot be written is named" \
  "MUTANTS_REPORT_FILE '$d.no-such-dir/report' cannot be written"
says "a report file that cannot be written leaves the report in the output" \
  "6 tested: 2 caught, 2 survived, 1 timed out, 1 unviable"
# MUTANTS_REPORT_ROOT: the report is written where it names the tree's top level, by another path
# too, and not where it names another tree, a directory inside the tree, or nothing.
ln -s "$d" "$d.link"
sense "$d" base STUB_RC=3 STUB_OUTCOMES="$outcomes" MUTANTS_REPORT_FILE="$d.report" \
  MUTANTS_REPORT_ROOT="$d.link"
reports "the report is written where MUTANTS_REPORT_ROOT names the tree by another path" \
  "6 tested: 2 caught, 2 survived, 1 timed out, 1 unviable"
other="$(repo other-tree)"
sense "$d" base STUB_RC=3 STUB_OUTCOMES="$outcomes" MUTANTS_REPORT_FILE="$d.report" \
  MUTANTS_REPORT_ROOT="$other"
check "where MUTANTS_REPORT_ROOT names another tree the sensor exits 0" test "$rc" -eq 0
check "where MUTANTS_REPORT_ROOT names another tree the sensor writes no report file" test ! -e "$d.report"
check "where MUTANTS_REPORT_ROOT names another tree the output is as it is without a report file" \
  test "$out" == "$unset_out"
sense "$d" base STUB_RC=3 STUB_OUTCOMES="$outcomes" MUTANTS_REPORT_FILE="$d.report" \
  MUTANTS_REPORT_ROOT="$d/crates"
check "where MUTANTS_REPORT_ROOT names a directory inside the tree the sensor writes no report file" \
  test ! -e "$d.report"
sense "$d" base STUB_RC=3 STUB_OUTCOMES="$outcomes" MUTANTS_REPORT_FILE="$d.report" MUTANTS_REPORT_ROOT=
check "where MUTANTS_REPORT_ROOT is empty the sensor writes no report file" test ! -e "$d.report"
rm -f "$d.report"
out="$(env -u MUTANTS_REPORT_ROOT STUB_LOG="$d.log" STUB_DIFF="$d.diff" PATH="$stub:$PATH" STUB_RC=3 \
  STUB_OUTCOMES="$outcomes" MUTANTS_REPORT_FILE="$d.report" bash "$SENSOR" --root "$d" --by-hand base 2>&1)"
rc=$?
check "without MUTANTS_REPORT_ROOT the sensor exits 0" test "$rc" -eq 0
check "without MUTANTS_REPORT_ROOT the sensor writes no report file" test ! -e "$d.report"
check "without MUTANTS_REPORT_ROOT the output is as it is without a report file" test "$out" == "$unset_out"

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
sense "$d" base MUTANTS_BOUND_SECONDS=1 STUB_HANG=1 MUTANTS_REPORT_FILE="$d.report" STUB_OUTCOMES="caught=crates/fix/src/lib.rs:7:5: replace above -> bool with true
missed=crates/fix/src/lib.rs:9:17: delete ! in above"
check "a run the bound ends exits 0" test "$rc" -eq 0
says "a run the bound ends names the bound" "the bound of 1 s (MUTANTS_BOUND_SECONDS) ended the run"
says "a run the bound ends counts what cargo-mutants wrote so far" "so far 2 tested: 1 caught, 1 survived, 0 timed out, 0 unviable"
says "a run the bound ends lists the survivors so far" "survived: crates/fix/src/lib.rs:9:17: delete ! in above"
check "a run the bound ends is no failure of cargo-mutants" test -z "$(grep -F 'could not test' <<< "$out")"
reports "a run the bound ends names the bound and the counts so far in the report file" \
  "the bound of 1 s (MUTANTS_BOUND_SECONDS) ended the run, and the rest of the change is untested — so far 2 tested: 1 caught, 1 survived, 0 timed out, 0 unviable"
reports "a run the bound ends lists the survivors so far in the report file" \
  "survived: \`crates/fix/src/lib.rs:9:17: delete ! in above\`"
sense "$d" base MUTANTS_BOUND_SECONDS=1 STUB_HANG=1 STUB_NO_FILES=1 MUTANTS_REPORT_FILE="$d.report"
check "a run the bound ends before an outcome file exits 0" test "$rc" -eq 0
says "a run the bound ends before an outcome file names the bound" \
  "the bound of 1 s (MUTANTS_BOUND_SECONDS) ended the run before cargo-mutants wrote an outcome"
reports "a run the bound ends before an outcome file names the bound in the report file" \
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
sense "$d" base CI=false MUTANTS_REPORT_FILE="$d.report"
check "outside CI and without --by-hand the sensor exits 0" test "$rc" -eq 0
reports "outside CI and without --by-hand the report file says the sensor does not run here" \
  "runs in CI and by hand, not in this run"
one_line "outside CI and without --by-hand the report file says so in one line"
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

# --- the report on the host's summary ---------------------------------------------------------

# The host's variable for the summary of a step, held apart so that this file does not name it:
# no script under scripts/ outside a host's adapter may (NUC-host-is-an-adapter).
summary_var="GITHUB_STEP""_SUMMARY"
adapter_dir="scripts/host"

# steps <workflow> — each line of the workflow's steps behind the number of its step and a tab,
# comments and blank lines left out; the steps of a job count on from a thousand above the last
# job's, so that no step follows the last step of another job.
# shellcheck disable=SC2317,SC2329 # run by check
steps() {
  awk '
    /^[[:space:]]*steps:[[:space:]]*$/ { item = -1; n += 1000; on = 1; next }
    on && /^[[:space:]]*(#.*)?$/ { next }
    on {
      match($0, /^ */)
      if (item < 0 && $0 ~ /^ *- /) item = RLENGTH
      if (item < 0 || RLENGTH < item || (RLENGTH == item && $0 !~ /^ *- /)) { on = 0; next }
      if (RLENGTH == item) n++
      printf "%d\t%s\n", n, $0
    }' "$1"
}

# step <workflow> <offset> — the lines of the step <offset> steps after the one whose 'run' line
# is 'nuc gate --ci', '--verbose' before '--ci' or not, 0 that step itself; none prints nothing.
# shellcheck disable=SC2317,SC2329 # run by check
step() {
  local all n
  all="$(steps "$1")"
  local gate=$'^[0-9]+\t[[:space:]]*(-[[:space:]]+)?run:[[:space:]]+'
  gate+='nuc[[:space:]]+gate([[:space:]]+--verbose)?[[:space:]]+--ci([[:space:]]|$)'
  n="$(grep -E "$gate" \
    <<< "$all" | head -n 1 | cut -f 1)"
  [[ -z "$n" ]] || grep $'^'"$((n + $2))"$'\t' <<< "$all" | cut -f 2-
}

# report_env <lines> — the value a step's env gives MUTANTS_REPORT_FILE; none prints nothing.
# shellcheck disable=SC2317,SC2329 # run by check
report_env() {
  sed -n 's/^[[:space:]]*MUTANTS_REPORT_FILE:[[:space:]]*\(.*[^[:space:]]\)[[:space:]]*$/\1/p' <<< "$1" | head -n 1
}

# sets_report <workflow> — the env of the gate step sets MUTANTS_REPORT_FILE to a file in the
# runner's temporary directory.
# shellcheck disable=SC2317,SC2329 # run by check
sets_report() {
  [[ "$(report_env "$(step "$1" 0)")" =~ ^\$\{\{[[:space:]]*runner\.temp[[:space:]]*\}\}/[^[:space:]]+$ ]]
}

# root_env <lines> — the value a step's env gives MUTANTS_REPORT_ROOT; none prints nothing.
# shellcheck disable=SC2317,SC2329 # run by check
root_env() {
  sed -n 's/^[[:space:]]*MUTANTS_REPORT_ROOT:[[:space:]]*\(.*[^[:space:]]\)[[:space:]]*$/\1/p' <<< "$1" | head -n 1
}

# sets_root <workflow> — the env of the gate step sets MUTANTS_REPORT_ROOT to the job's
# workspace, the work tree nuc gate reads.
# shellcheck disable=SC2317,SC2329 # run by check
sets_root() {
  [[ "$(root_env "$(step "$1" 0)")" =~ ^\$\{\{[[:space:]]*github\.workspace[[:space:]]*\}\}$ ]]
}

# always_after <workflow> — the step after the gate step runs whether that step passed or failed.
# shellcheck disable=SC2317,SC2329 # run by check
always_after() {
  grep -qE '^[[:space:]]*(-[[:space:]]+)?if:[[:space:]]*always\(\)[[:space:]]*$' <<< "$(step "$1" 1)"
}

# appends_report <workflow> — the step after the gate step names the same file in its env and
# appends it, where it exists, to the host's summary file.
# shellcheck disable=SC2317,SC2329 # run by check
appends_report() {
  local next file
  next="$(step "$1" 1)" file="$(report_env "$(step "$1" 0)")"
  [[ -n "$file" && "$(report_env "$next")" == "$file" ]] \
    && grep -qF -- "-f \"\$MUTANTS_REPORT_FILE\"" <<< "$next" \
    && grep -qF -- "cat \"\$MUTANTS_REPORT_FILE\" >> \"\$$summary_var\"" <<< "$next"
}

# fails <condition...> — the condition does not hold.
# shellcheck disable=SC2317,SC2329 # run by check
fails() { ! "$@"; }

# names_summary <root> — the files under <root>/scripts/ outside a host's adapter that name the
# host's variable for the summary, one a line; none prints nothing.
names_summary() {
  grep -rlF -- "$summary_var" "$1/scripts" 2> /dev/null | grep -v "^$1/$adapter_dir/" || true
}

if [[ -f "$workflow" ]]; then
  check "the gate step sets MUTANTS_REPORT_FILE in its env to a file in the runner's temp directory" \
    sets_report "$workflow"
  check "the gate step sets MUTANTS_REPORT_ROOT in its env to the job's workspace" \
    sets_root "$workflow"
  check "the step after the gate step runs whether the gate step passed or failed" \
    always_after "$workflow"
  check "the step after the gate step appends that file, where it exists, to the host's summary file" \
    appends_report "$workflow"
  # Copies that break one each: the gate step's env without the file's variable, or without the
  # root's, the next step without 'if: always()', the next step naming another file.
  awk '/^[[:space:]]*MUTANTS_REPORT_FILE:/ && !done { done = 1; next } { print }' "$workflow" \
    > "$work/checks-without.yml"
  sed '/^[[:space:]]*MUTANTS_REPORT_ROOT:/d' "$workflow" > "$work/checks-without-root.yml"
  sed '/^[[:space:]]*if:[[:space:]]*always()[[:space:]]*$/d' "$workflow" > "$work/checks-not-always.yml"
  awk '/^[[:space:]]*MUTANTS_REPORT_FILE:/ && ++seen == 2 { sub(/mutants-report/, "other-report") } { print }' \
    "$workflow" > "$work/checks-other-file.yml"
  for copy in without without-root not-always other-file; do
    check "the copy of the workflow '$copy' differs from it" \
      test "$(cat "$work/checks-$copy.yml")" != "$(cat "$workflow")"
  done
  check "a workflow whose gate step does not set MUTANTS_REPORT_FILE is seen" \
    fails sets_report "$work/checks-without.yml"
  check "a workflow whose gate step does not set MUTANTS_REPORT_ROOT is seen" \
    fails sets_root "$work/checks-without-root.yml"
  check "a workflow whose step after the gate step runs only on success is seen" \
    fails always_after "$work/checks-not-always.yml"
  check "a workflow whose step after the gate step appends another file is seen" \
    fails appends_report "$work/checks-other-file.yml"
fi
check "no script under scripts/ outside a host's adapter names the host's summary variable" \
  test -z "$(names_summary "$ROOT")"
names="$work/names"
mkdir -p "$names/scripts/lib" "$names/$adapter_dir/github"
echo "echo hi >> \"\$$summary_var\"" > "$names/$adapter_dir/github/report.sh"
echo "echo mutants" > "$names/scripts/lib/report.sh"
check "a script in a host's adapter may name the host's summary variable" test -z "$(names_summary "$names")"
echo "echo mutants >> \"\$$summary_var\"" > "$names/scripts/lib/report.sh"
check "a script outside a host's adapter that names the host's summary variable is seen" \
  test "$(names_summary "$names")" == "$names/scripts/lib/report.sh"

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
  out="$(MUTANTS_REPORT_FILE="$d.report" MUTANTS_REPORT_ROOT="$d" \
    bash "$SENSOR" --root "$d" --by-hand base 2>&1)"; rc=$?
  report="$(cat "$d.report" 2> /dev/null)"
  check "a branch no test reaches exits 0" test "$rc" -eq 0
  says "a branch no test reaches is the one survivor" "6 tested: 5 caught, 1 survived, 0 timed out, 0 unviable"
  says "the survivor is named by its file and line" "survived: crates/fix/src/lib.rs:9:17: delete ! in above"
  reports "the report file counts the one survivor" "6 tested: 5 caught, 1 survived, 0 timed out, 0 unviable"
  reports "the report file names the survivor by its file and line" \
    "survived: \`crates/fix/src/lib.rs:9:17: delete ! in above\`"
  check "the real run leaves the tree as it was" test "$(git -C "$d" status --porcelain)" == " M crates/fix/src/lib.rs"

  d="$(repo real-test-only)"
  printf '%s\n' "$BASE_LIB" '' '#[test]' 'fn one_is_not_two() {' '    assert_ne!(one(), 2);' '}' \
    > "$d/crates/fix/src/lib.rs"
  out="$(bash "$SENSOR" --root "$d" --by-hand base 2>&1)"; rc=$?
  check "a change that only adds a test exits 0" test "$rc" -eq 0
  says "a change that only adds a test holds no mutant" "hold no mutant — nothing to mutate"
fi

summary "Mutants sensor self-test"
