#!/usr/bin/env bash
#
# Self-test of scripts/report-private-values.sh.
#
# Verifies: NUC-checks-run-by-nuc
#
# The cases of the table scripts/fixtures/report-private-values.txt each build a throwaway git
# repository under a temporary directory, write a list of made-up values of their own outside it,
# run the sensor with HOME at a temporary directory and the variable that names the list set to
# that list alone, or unset, and assert the exit code 0, the places the output names, and that the
# output holds no part of a value. Its own cases below hold that nuc.toml declares the sensor, that
# the sensor without a list says so in one line, that no file of the session's reach but this one
# sets the variable, and the arguments the sensor refuses.
#
# Inputs: scripts/report-private-values.sh scripts/fixtures/report-private-values.txt nuc.toml scripts/lib/ .agents/lib/ .github/ .claude/ .agents/ docs/plan/
#
# Usage:
#     scripts/test-report-private-values.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
SENSOR="$ROOT/scripts/report-private-values.sh"
TABLE="$ROOT/scripts/fixtures/report-private-values.txt"

# Whatever list the shell that runs this names, the maintainer's included, no case reads it: each
# case names a list it wrote itself, or none.
unset SCOUT_PRIVATE_VALUES

# repo <name> — a git repository with the branch main of one commit, which holds base.txt, and
# the branch 'work' off it, checked out; printed as its path.
repo() {
  local dir="$work/$1"
  mkdir -p "$dir"
  git -C "${dir:?}" init -q -b main
  git -C "$dir" config user.email test@example.invalid
  git -C "$dir" config user.name test
  echo base > "$dir/base.txt"
  git -C "$dir" add base.txt
  git -C "$dir" commit -q -m base
  git -C "$dir" switch -q -c work
  echo "$dir"
}

# write <dir> <file> <text> — the file written with the text, '\n' breaking the line.
write() {
  fixture "$1"
  mkdir -p "$(dirname "$1/$2")"
  printf '%b\n' "$3" > "$1/$2"
}

# forms <value> — the value, and for a MAC address in one of its four forms each of the others,
# one a line, in lower case: the oracle of the leak check, written apart from the sensor's.
forms() {
  local v="${1,,}" h
  h="${v//[:.-]/}"
  echo "$v"
  if [[ "$h" =~ ^[0-9a-f]{12}$ && ( "$v" == "$h" || "$v" =~ ^([0-9a-f]{2}[:-]){5}[0-9a-f]{2}$ \
        || "$v" =~ ^[0-9a-f]{4}\.[0-9a-f]{4}\.[0-9a-f]{4}$ ) ]]; then
    echo "${h:0:2}:${h:2:2}:${h:4:2}:${h:6:2}:${h:8:2}:${h:10:2}"
    echo "${h:0:2}-${h:2:2}-${h:4:2}-${h:6:2}-${h:8:2}-${h:10:2}"
    echo "${h:0:4}.${h:4:4}.${h:8:4}"
    echo "$h"
  fi
}

# leaks <output> <value...> — whether the output holds a run of five characters of a value, or a
# shorter value whole, in any case and any form of a MAC address.
leaks() {
  local out="${1,,}" v f i k
  shift
  for v in "$@"; do
    while IFS= read -r f; do
      k=$((${#f} < 5 ? ${#f} : 5))
      for ((i = 0; i + k <= ${#f}; i++)); do
        [[ "$out" == *"${f:i:k}"* ]] && return 0
      done
    done < <(forms "$v")
  done
  return 1
}

# expectation <dir> <output> <expectation> — whether the output meets one expectation of a case.
expectation() {
  local dir="$1" out="$2" field="$3" n part
  local -a parts
  if [[ "$field" =~ ^lines\ ([0-9]+)$ ]]; then
    n="$(grep -cv '^[[:space:]]*$' <<< "$out")"
    [[ "$n" == "${BASH_REMATCH[1]}" ]]
    return
  fi
  mapfile -t parts <<< "${field// @ /$'\n'}"
  field="${parts[0]}"
  for part in "${parts[@]:1}"; do
    [[ "$part" =~ ^HEAD(~[0-9]+)?$ ]] && part="$(git -C "$dir" rev-parse --short "$part")"
    field+=" @ $part"
  done
  table_holds "$out" "$field"
}

# The cases of the table.
i=0
while IFS= read -r line; do
  table_row "$line" "^[!a-z].* \\| .+ \\| .+$" || continue
  i=$((i + 1))
  want="${line%% | *}" rest="${line#* | }"
  name="${rest%% | *}" tree="${rest#* | }"
  d="$(repo "case-$i")"
  list="$work/lists/case-$i/values" home="$work/homes/case-$i"
  mkdir -p "${list%/*}" "$home"
  env=(-u SCOUT_PRIVATE_VALUES) values=()
  while IFS= read -r step; do
    verb="${step%% *}" arg="${step#* }"
    case "$verb" in
      list) printf '%s\n' "$arg" >> "$list"; values+=("$arg"); env=("SCOUT_PRIVATE_VALUES=$list") ;;
      comment) printf '%s\n' "${arg//\\s/ }" >> "$list"; env=("SCOUT_PRIVATE_VALUES=$list") ;;
      empty) env=("SCOUT_PRIVATE_VALUES=") ;;
      missing) env=("SCOUT_PRIVATE_VALUES=$work/lists/case-$i/none") ;;
      homelist)
        mkdir -p "$home/.config/scout"
        printf '%s\n' "$arg" >> "$home/.config/scout/private-values"; values+=("$arg") ;;
      stage) write "$d" "${arg%% *}" "${arg#* }"; git -C "$d" add -- "${arg%% *}" ;;
      commit)
        write "$d" "${arg%% *}" "${arg#* }"; git -C "$d" add -- "${arg%% *}"
        git -C "$d" commit -q -m work ;;
      edit) write "$d" "${arg%% *}" "${arg#* }" ;;
      message) git -C "$d" commit -q --allow-empty -m "$(printf '%b' "$arg")" ;;
      config) git -C "$d" config "${arg%% *}" "${arg#* }" ;;
      touch) : > "$d/$arg"; git -C "$d" add -- "$arg" ;;
      merge)
        git -C "$d" switch -q -c side main; write "$d" side.txt side; git -C "$d" add side.txt
        git -C "$d" commit -q -m side; git -C "$d" switch -q work
        git -C "$d" merge -q --no-ff --no-commit side > /dev/null 2>&1
        write "$d" "${arg%% *}" "${arg#* }"; git -C "$d" add -- "${arg%% *}"
        git -C "$d" commit -q -m merge ;;
      conflict)
        git -C "$d" switch -q -c side; write "$d" base.txt theirs; git -C "$d" commit -q -am side
        git -C "$d" switch -q work; write "$d" base.txt ours; git -C "$d" commit -q -am ours
        git -C "$d" merge -q side > /dev/null 2>&1
        write "$d" base.txt "$arg" ;;
      *) echo "fixture table: unknown step '$step' in: $line" >&2; exit 2 ;;
    esac
  done <<< "${tree//; /$'\n'}"
  out="$(cd "$d" && env "${env[@]}" HOME="$home" bash "$SENSOR" --root "$d" 2>&1)"; rc=$?
  ok=1
  [[ "$rc" == 0 ]] || ok=0
  mapfile -t fields <<< "${want// & /$'\n'}"
  for field in "${fields[@]}"; do expectation "$d" "$out" "$field" || ok=0; done
  if ((${#values[@]})) && leaks "$out" "${values[@]}"; then
    ok=0
    echo "FAIL: $name — the output holds a part of a value" >&2
  fi
  if ((ok)); then
    passed=$((passed + 1))
  else
    failed=$((failed + 1))
    echo "FAIL: $name (expected exit 0 with '$want', exit $rc)" >&2
    printf '    %s\n' "$out" >&2
  fi
done < "$TABLE"
check "the table holds cases" test "$i" -gt 0

# expect <exit code> <name> <needle> [args...] — run the sensor on the fixture $d, without a list
# and with HOME at an empty directory; its output must contain the needle.
expect() {
  local want="$1" name="$2" needle="$3" out rc
  shift 3
  mkdir -p "$work/home-empty"
  out="$(cd "$d" && env -u SCOUT_PRIVATE_VALUES HOME="$work/home-empty" bash "$SENSOR" --root "$d" "$@" 2>&1)"; rc=$?
  if [[ $rc -eq "$want" && "$out" == *"$needle"* ]]; then passed=$((passed + 1)); return; fi
  failed=$((failed + 1))
  echo "FAIL: $name (exit $rc, want $want)" >&2
  printf '    %s\n' "$out" >&2
}

d="$(repo args)"
expect 2 "an option the sensor does not read exits 2" "unknown argument '--bogus'" --bogus
expect 2 "a third positional argument exits 2" "unknown argument 'c'" a b c
expect 0 "without a list, a base that names no commit is not read" "[private/list:unnamed]" no-such-ref

# A table of nuc.toml declares the sensor, so that nuc gate runs it, in the hooks and in CI; its
# run hands it no variable (criterion 9).
# table_run <label> — the run line of the table of nuc.toml with that label; none prints nothing.
table_run() { grep -A1 -xF "label = \"$1\"" "$ROOT/nuc.toml" | sed -n 2p; }
check "nuc.toml declares the sensor" \
  test "$(table_run "Private values sensor")" \
  == 'run = ["bash", "scripts/report-private-values.sh"]'
check "nuc.toml declares the self-test" \
  test "$(table_run "Private values sensor self-test")" \
  == 'run = ["bash", "scripts/test-report-private-values.sh"]'

# Where no variable is set, as in CI and every session's run, the sensor on this repository says
# in one line that no list is named.
mkdir -p "$work/home-ci"
out="$(env -u SCOUT_PRIVATE_VALUES HOME="$work/home-ci" CI=true bash "$SENSOR" 2>&1)"; rc=$?
check "in CI the sensor exits 0" test "$rc" -eq 0
check "in CI the sensor prints one line" test "$(grep -cv '^[[:space:]]*$' <<< "$out")" -eq 1
check "in CI that line says no list is named" table_holds "$out" private/list:unnamed

# assigners <root> — nuc.toml and the files under scripts/, .github/, .claude/, .agents/, and
# docs/plan/ of a tree, tracked or not but for what git ignores, that assign, export, or declare
# the variable, as a shell does or a workflow's env does; this self-test is left out. Mentioned in
# prose, as its name in backticks, it is no assignment. The name is assembled, so that this file
# holds no line the pattern matches but its own assignments above. nuc.toml holds the run lines
# of the checks, as the runner under scripts/ did before it.
assigners() {
  local name="SCOUT_PRIVATE""_VALUES"
  git -C "$1" ls-files -z -co --exclude-standard -- nuc.toml scripts .github .claude .agents \
    docs/plan \
    | grep -zvx 'scripts/test-report-private-values.sh' \
    | (cd "$1" && xargs -0 -r grep -IlE \
        "(^|[^A-Za-z0-9_])(${name}(\[[^]]*\])?\+?=|(export|declare|typeset|readonly|local|setenv)[[:space:]]+(-[a-zA-Z]+[[:space:]]+)*([A-Z_][A-Z0-9_]*(=[^[:space:]]*)?[[:space:]]+)*$name([^A-Za-z0-9_]|$)|${name}[[:space:]]*:[[:space:]]|[\"']${name}[\"'][[:space:]]*:)" 2>/dev/null)
}

# No file within a session's reach sets the variable (criterion 10), and the search sees one that
# does, on a copy of those paths.
found="$(assigners "$ROOT")"
searched="nuc.toml nor a file under scripts/, .github/, .claude/, .agents/, or docs/plan/"
check "neither $searched sets the variable${found:+: $found}" test -z "$found"
copy="$work/copy"
mkdir -p "$copy"
git -C "$copy" init -q -b main
(cd "$ROOT" && git ls-files -z -- nuc.toml scripts .github .claude .agents docs/plan \
  | tar --null -T - -cf -) | tar -xf - -C "$copy"
name="SCOUT_PRIVATE""_VALUES"
for planted in \
  "scripts/planted.sh|export $name=/tmp/x" \
  "scripts/planted.sh|$name=/tmp/x nuc gate" \
  "scripts/planted.sh|export $name" \
  ".github/workflows/planted.yml|      $name: /tmp/x" \
  ".claude/settings.json|{ \"env\": { \"$name\": \"/tmp/x\" } }" \
  ".agents/skills/planted.md|Run \`$name=~/.config/scout/private-values nuc gate\`." \
  "docs/plan/planted.md|declare -x $name=/tmp/x" \
  "nuc.toml|run = [\"env\", \"$name=/tmp/x\", \"bash\", \"x.sh\"]"; do
  file="${planted%%|*}"
  had="$(cat "$copy/$file" 2>/dev/null)"
  mkdir -p "$(dirname "$copy/$file")"
  printf '%s\n' "${planted#*|}" >> "$copy/$file"
  check "the search finds a file that sets the variable: ${planted#*|}" \
    test "$(assigners "$copy")" == "$file"
  if [[ -n "$had" ]]; then printf '%s\n' "$had" > "$copy/$file"; else rm -f "$copy/$file"; fi
done
check "the copy is clean again" test -z "$(assigners "$copy")"
# shellcheck disable=SC2016 # backticks of Markdown, written as they stand
printf 'The sensor reads the list `%s` names.\n' "$name" > "$copy/docs/plan/prose.md"
check "a mention in prose is no assignment" test -z "$(assigners "$copy")"

summary "Private values sensor self-test"
