#!/usr/bin/env bash
#
# Self-test of scripts/check-avoided-terms.sh.
#
# Each case builds a repository with a glossary of its own, writes a Rust source or a schema into
# it before and after a change, and asserts the exit code and the file, line, identifier, and
# word of the line that names an avoided term. The cases stand in the table
# scripts/fixtures/check-avoided-terms.txt, which says its format and what each case decides, so
# that a port of the check is held to them. The cases below the table hold the checkout CI has, the
# arguments, and a glossary without an _Avoid:_ list.
#
# Verifies: NUC-documents-are-fixed
# Inputs: scripts/check-avoided-terms.sh scripts/lib/ scripts/fixtures/check-avoided-terms.txt
#
# Usage:
#     scripts/test-check-avoided-terms.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/selftest.sh"
CHECK="$ROOT/scripts/check-avoided-terms.sh"
TABLE="$ROOT/scripts/fixtures/check-avoided-terms.txt"

GLOSSARY='# Glossary

List each synonym under _Avoid:_ as one to three words.

- **Collector** — the program that queries devices.
  _Avoid:_ poller.
- **Device** — one unit the system recognizes.
  _Avoid:_ node.
- **Edge port** — a port at the border of a scope.
- **Link** — a connection between two ends.
  _Avoid:_ edge.
- **Scope** — a named part of the network.
  _Avoid:_ network area.'

# commit_in <dir> <subject> — commit what is staged.
commit_in() {
  git -C "${1:?}" -c user.name=fixture -c user.email=fixture@example.invalid commit -q -m "$2"
}

# repo <name> [<glossary>] — a fixture repository on main whose first commit holds the glossary,
# printed as its path.
repo() {
  local dir="$work/$1"
  mkdir -p "$dir/docs"
  git -C "${dir:?}" init -q -b main
  printf '%s\n' "${2-$GLOSSARY}" > "$dir/docs/GLOSSARY.md"
  git -C "$dir" add docs/GLOSSARY.md
  commit_in "$dir" start
  echo "$dir"
}

# write <dir> <file> <text> — write the text into the file, each '\n' a line break.
write() {
  mkdir -p "$(dirname "$1/$2")"
  printf '%s\n' "${3//\\n/$'\n'}" > "$1/$2"
}

# table_cases <prefix> — run each case of the table against $CHECK.
table_cases() {
  local n=0 line want needle name how file before after d out rc
  local -a args
  while IFS= read -r line; do
    table_row "$line" "^(pass|fail) \\| " || continue
    n=$((n + 1))
    IFS=$'\x1f' read -r want needle name how file before after <<< "${line// | /$'\x1f'}"
    d="$(repo "$1-$n")"
    fixture "$d"
    if [[ "$before" != - ]]; then
      write "$d" "$file" "$before"
      git -C "$d" add -- "$file" && commit_in "$d" before
    fi
    write "$d" "$file" "$after"
    case "$how" in
      tree) args=() ;;
      commit)
        git -C "$d" checkout -q -b change
        git -C "$d" add -- "$file" && commit_in "$d" change
        args=() ;;
      *) echo "fixture table: unknown way '$how' in '$name'" >&2; exit 2 ;;
    esac
    out="$(bash "$CHECK" --root "$d" "${args[@]}" 2>&1)"; rc=$?
    table_case "$name" "$want" "$needle" "$rc" "$out"
  done < "$TABLE"
  ((n > 0)) || { echo "FAIL: no case read from $TABLE" >&2; failed=$((failed + 1)); }
}
table_cases table

# --- the checkout CI has -------------------------------------------------------------------------

# A pull request's merge checkout: a detached merge commit of the change into main, main known only
# as origin/main, no local main, and a clean tree. Only the merge base with origin/main finds the
# change; a check that reads the working tree against HEAD finds nothing.
d="$(repo ci)"
git -C "$d" checkout -q -b change
write "$d" crates/a/src/lib.rs "pub enum Node { A }"
git -C "$d" add -- crates/a/src/lib.rs && commit_in "$d" change
git -C "$d" checkout -q main
write "$d" README.md "main moved on"
git -C "$d" add -- README.md && commit_in "$d" moved
git -C "$d" checkout -q --detach main
git -C "$d" -c user.name=fixture -c user.email=fixture@example.invalid merge -q --no-ff -m merge change
git -C "$d" update-ref refs/remotes/origin/main main
git -C "$d" branch -q -D main change
out="$(bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "a detached merge commit with origin/main only fails on its change" \
  test "$rc" -eq 1 -a -n "$(grep -F 'crates/a/src/lib.rs:1' <<< "$out")"
git -C "$d" checkout -q --detach origin/main
out="$(bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "a checkout of origin/main itself passes" test "$rc" -eq 0

# A checkout of depth 1: neither origin/main nor main.
git -C "$d" update-ref -d refs/remotes/origin/main
out="$(env -u CI bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "no main to compare with passes locally, with a note" \
  test "$rc" -eq 0 -a -n "$(grep -F 'nothing to compare' <<< "$out")"
out="$(CI=true bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "no main to compare with fails in CI" \
  test "$rc" -eq 2 -a -n "$(grep -F 'origin/main' <<< "$out")"

# --- the glossary and the arguments --------------------------------------------------------------

d="$(repo bare '# Glossary

- **Device** — one unit the system recognizes.')"
write "$d" crates/a/src/lib.rs "struct Node;"
out="$(bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "a glossary without an _Avoid:_ list passes" test "$rc" -eq 0

d="$(repo args)"
out="$(bash "$CHECK" --root "$d" nothing HEAD 2>&1)"; rc=$?
check "a base that names no commit is refused" test "$rc" -eq 2 -a -n "$out"
out="$(bash "$CHECK" --root "$d" main HEAD extra 2>&1)"; rc=$?
check "a third argument is refused" test "$rc" -eq 2

# --- summary -------------------------------------------------------------------------------------

summary "Avoided terms check self-test"
