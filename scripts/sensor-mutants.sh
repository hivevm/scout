#!/usr/bin/env bash
#
# Sensor: mutants on the diff (OPS-mutants-on-the-diff).
#
# Runs cargo-mutants on the lines a change alters in the Rust source under crates/, by
# 'cargo mutants --in-diff', and counts the mutants it tested and how each ended: caught,
# survived, timed out, or unviable, which is a mutant that does not build. It lists each survivor by
# its file, line, and replacement, as cargo-mutants names it. A survivor is a finding for the
# review: the hand-off gives each one a reason or a test (OPS-mutants-on-the-diff §7). The sensor
# fails nothing (§5), so it exits 0 on survivors, on a change without Rust source (§6), without
# cargo-mutants, and where cargo-mutants itself could not run, such as on a red baseline, which the
# build check reports.
#
# The change is the diff of the working tree against the base, limited to the files '*.rs' under
# crates/: cargo-mutants copies the working tree and mutates the copy, so the diff it reads has to
# be the tree it copies. A file git does not track is in no diff: a session adds a new file, or
# commits it, before it runs the sensor. The output of cargo-mutants goes to a temporary
# directory and leaves the tree as it was.
# The mutants run one at a time unless CARGO_MUTANTS_JOBS says otherwise, which cargo-mutants reads
# itself (OPS-mutants-on-the-diff, Latitude).
#
# It runs in CI and by hand, never in a local run of the checks (OPS-mutants-on-the-diff, and the
# maintainer's answer to its follow-up). It runs cargo-mutants where CI=true, or where a session
# asks with --by-hand; anywhere else, as in a local run of check-all.sh or of the hooks, it says so
# and exits at once. The hooks read the runner's list by 'nuc gate', which runs each line whatever
# condition stands around it, so the sensor decides itself. In CI it reads the pull request's base,
# which check-all.sh gets by --ci; a run started by hand on a branch reads the merge base with
# main; on a push to main and the weekly run that merge base is the head itself, and there is
# nothing to mutate. Where cargo-mutants is missing it says so and skips; the Dev Container and
# the CI job install it at the version they pin.
#
# Needs cargo and cargo-mutants beside bash and git. Usage:
#     scripts/sensor-mutants.sh [--root <dir>] [--by-hand] [base]
# Without a base, the merge base of HEAD with origin/main (else main) is used; CI passes the pull
# request's base. A base of zeros counts as none. Exit code 0 always, except 2 on a base that does
# not resolve, an argument it does not read, or a root that is no directory.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=lib/git.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/git.sh"

# shellcheck source-path=SCRIPTDIR source=lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/root.sh"
usage="scripts/sensor-mutants.sh [--root <dir>] [--by-hand] [base]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
set -- "${ARGS[@]}"
by_hand=0
if [[ "${1:-}" == --by-hand ]]; then by_hand=1; shift; fi
rest_args "${BASH_SOURCE[0]}" "$usage" 1 "$@"

name="Mutants sensor"
if ((!by_hand)) && [[ "${CI:-}" != true ]]; then
  echo "$name: runs in CI and by hand, not in this run — scripts/sensor-mutants.sh --by-hand runs it here."
  exit 0
fi
resolve_change "$name" "${1:-}" || exit 0
short_base="$(git rev-parse --short "$CHANGE_BASE")"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

git -c core.quotePath=false diff --no-color --no-ext-diff "$CHANGE_BASE" -- ':(glob)crates/**/*.rs' \
  > "$tmp/diff"
if [[ ! -s "$tmp/diff" ]]; then
  echo "$name ($short_base..working tree): the change alters no Rust source under crates/ — nothing to mutate."
  exit 0
fi

if ! cargo mutants --version > /dev/null 2>&1; then
  echo "$name: cargo-mutants is not installed — skipped; the Dev Container and CI install it (OPS-mutants-on-the-diff)."
  exit 0
fi

# cargo-mutants exits 0 where every mutant is caught, 2 on a survivor, 3 on a timeout, 4 on a red
# baseline, and 1 on an error of its own; it writes one file per outcome, one mutant a line. Where
# the change holds no mutant it exits 0 and writes none.
# --test-workspace=true: each mutant is tested by the tests of the whole workspace, not of its own
# crate alone, since the tests of core-app run in app and in the adapters; without it, a mutant
# those tests catch is reported as a survivor.
cargo mutants --in-diff "$tmp/diff" --output "$tmp" --test-workspace=true > "$tmp/log" 2>&1
rc=$?
out="$tmp/mutants.out"
if ((rc == 0)) && [[ ! -f "$out/caught.txt" ]]; then
  echo "$name ($short_base..working tree): the lines the change alters under crates/ hold no mutant — nothing to mutate."
  exit 0
fi
if ((rc != 0 && rc != 2 && rc != 3)) || [[ ! -f "$out/caught.txt" ]]; then
  echo "$name ($short_base..working tree): cargo-mutants could not test the change (exit $rc) — its last lines:"
  grep -v '^[[:space:]]*$' "$tmp/log" | tail -n 10 | sed 's/^/  /'
  exit 0
fi

# count <outcome> — the mutants cargo-mutants lists under that outcome.
count() { grep -cv '^[[:space:]]*$' "$out/$1.txt" 2> /dev/null || true; }
caught="$(count caught)" missed="$(count missed)" timeout="$(count timeout)" unviable="$(count unviable)"
tested=$((caught + missed + timeout + unviable))

counts="$tested tested: $caught caught, $missed survived, $timeout timed out, $unviable unviable"
if ((missed == 0)); then
  echo "$name ($short_base..working tree): $counts."
else
  echo "$name ($short_base..working tree): $counts — each survivor needs a reason or a test in the hand-off (OPS-mutants-on-the-diff §7):"
  grep -v '^[[:space:]]*$' "$out/missed.txt" | sed 's/^/  - survived: /'
fi
if ((timeout)); then
  grep -v '^[[:space:]]*$' "$out/timeout.txt" | sed 's/^/  - timed out: /'
fi
exit 0
