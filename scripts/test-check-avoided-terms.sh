#!/usr/bin/env bash
#
# Self-test of scripts/check-avoided-terms.sh.
#
# Each case builds a repository with a glossary of its own, writes a Rust source or a schema into
# it before and after a change, and asserts the exit code and the file, line, identifier, and
# word of the line that names an avoided term. The cases stand in the table
# scripts/fixtures/check-avoided-terms.txt, which says its format and what each case decides, so
# that a port of the check is held to them. The reader counts a case of the outcome error, exit 2,
# itself, since table_case maps pass and fail only. The cases below the table hold the checkout CI
# has, a file renamed on a branch, the prefixes of byte and C literals, the arguments, a glossary
# without an _Avoid:_ list, an item marked 'alone', which writes a file besides the glossary, and
# the rows avoid_terms prints.
#
# Verifies: NUC-documents-are-fixed
#
# Usage:
#     scripts/test-check-avoided-terms.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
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

# exits_with <want> <exit code> <output> <field> — whether a run exited <want> and its output
# meets the field of a case of a table.
# shellcheck disable=SC2317,SC2329 # run by check
exits_with() { [[ "$2" == "$1" ]] && table_holds "$3" "$4"; }

# table_cases <prefix> — run each case of the table against $CHECK.
table_cases() {
  local n=0 line want needle name how file before after d out rc
  while IFS= read -r line; do
    table_row "$line" "^(pass|fail|error) \\| " || continue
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
      tree) ;;
      commit)
        git -C "$d" checkout -q -b change
        git -C "$d" add -- "$file" && commit_in "$d" change
        ;;
      *) echo "fixture table: unknown way '$how' in '$name'" >&2; exit 2 ;;
    esac
    out="$(bash "$CHECK" --root "$d" 2>&1)"; rc=$?
    if [[ "$want" == error ]]; then
      # table_case maps pass and fail only; an error is exit 2 and a key.
      [[ "$needle" != - ]] || { echo "fixture table: the case '$name' names no key" >&2; exit 2; }
      check "$name (expected error with '$needle', exit $rc)" exits_with 2 "$rc" "$out" "$needle"
    else
      table_case "$name" "$want" "$needle" "$rc" "$out"
    fi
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
git -C "$d" -c user.name=fixture -c user.email=fixture@example.invalid \
  merge -q --no-ff -m merge change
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

# --- a renamed file ------------------------------------------------------------------------------

# A file on main that holds an avoided word, renamed on a branch. The rename counts by the lines it
# changes: none when the file moves unchanged, the added line alone when it moves with one. Git
# finds renames by default unless diff.renames is false, so the check asks for them with -M; the
# fixture turns that setting off to hold the check to it.
held='struct Node;\nstruct Device;\nstruct Collector;\nstruct Link;'
renamed() {
  local d
  d="$(repo "$1")"
  [[ -z "$2" ]] || git -C "$d" config diff.renames "$2"
  write "$d" crates/a/src/lib.rs "$held"
  git -C "$d" add -- crates/a/src/lib.rs && commit_in "$d" before
  git -C "$d" checkout -q -b change
  mkdir -p "$d/crates/b/src"
  git -C "$d" mv crates/a/src/lib.rs crates/b/src/lib.rs
  [[ -z "$3" ]] || write "$d" crates/b/src/lib.rs "$held\n$3"
  git -C "$d" add -A && commit_in "$d" rename
  echo "$d"
}
d="$(renamed rename-default '' '')"
out="$(bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "a file renamed unchanged passes" test "$rc" -eq 0
d="$(renamed rename-off false '')"
out="$(bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "a file renamed unchanged passes with diff.renames false" test "$rc" -eq 0
d="$(renamed rename-added false 'struct Edge;')"
out="$(bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "a file renamed with a line added fails on that line" exits_with 1 "$rc" "$out" \
  'code/avoided-term:listed @ crates/b/src/lib.rs:5 @ Edge @ "edge"'
check "a file renamed with a line added fails on that line alone" \
  test -n "$(grep -F '1 identifier(s)' <<< "$out")"

# --- the prefixes of byte and C literals ---------------------------------------------------------

# The lexer reads b"…", c"…", and b'…' as one literal, so their prefix is no identifier. Only a
# glossary that avoids the prefix itself tells that from an identifier b or c before a plain
# literal; the glossary of the table avoids neither.
d="$(repo prefixes '# Glossary

- **Device** — one unit the system recognizes.
  _Avoid:_ b, c.')"
write "$d" crates/a/src/lib.rs "fn f() { let x = b\"x\"; let y = b'x'; let z = c\"x\"; }"
out="$(bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "the prefix of a byte string, a byte char, or a C string is no identifier" \
  test "$rc" -eq 0
d="$(repo prefix-ident '# Glossary

- **Device** — one unit the system recognizes.
  _Avoid:_ b, c.')"
write "$d" crates/a/src/lib.rs "fn f() { let b = 1; }"
out="$(bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "an identifier b of a glossary that avoids it fails" exits_with 1 "$rc" "$out" \
  'code/avoided-term:listed @ crates/a/src/lib.rs:1 @ b @ "b"'

# --- the glossary and the arguments --------------------------------------------------------------

d="$(repo bare '# Glossary

- **Device** — one unit the system recognizes.')"
write "$d" crates/a/src/lib.rs "struct Node;"
out="$(bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "a glossary without an _Avoid:_ list passes" test "$rc" -eq 0

# An item marked 'alone' reads as the item without that word.
d="$(repo alone '# Glossary

- **Collector** — the program that queries devices.
  _Avoid:_ poller alone.')"
write "$d" crates/a/src/lib.rs "fn f() { let pollers = 1; }"
out="$(bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "an item marked alone fails on its word, as an item without the mark" exits_with 1 "$rc" \
  "$out" 'code/avoided-term:listed @ crates/a/src/lib.rs:1 @ pollers @ "poller"'

# What avoid_terms prints of an item: 'A<TAB>word<TAB>term', three fields.
printf '%s\n' '# Glossary' '' '- **Collector** — the program that queries devices.' \
  '  _Avoid:_ poller alone, node.' > "$work/two-items.md"
rows="$(source "$ROOT/scripts/lib/rules.sh" && avoid_terms "$work/two-items.md" | grep $'^A\t')"
check "avoid_terms prints an item as three fields, none after the term" \
  test "$rows" == $'A\tpoller\tCollector\nA\tnode\tCollector'

d="$(repo args)"
out="$(bash "$CHECK" --root "$d" main 2>&1)"; rc=$?
check "an argument is refused" test "$rc" -eq 2 -a -n "$out"

# --- summary -------------------------------------------------------------------------------------

summary "Avoided terms check self-test"
