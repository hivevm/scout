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
# Usage:
#     scripts/test-report-private-values.sh
# Exit code 0 when every case passes, 1 otherwise, and 2 where a line of the table, a git command
# that builds a fixture, or a subject of a case is at fault.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
SENSOR="$ROOT/scripts/report-private-values.sh"
TABLE="$ROOT/scripts/fixtures/report-private-values.txt"

# Whatever list the shell that runs this names, the maintainer's included, no case reads it: each
# case names a list it wrote itself, or none.
unset SCOUT_PRIVATE_VALUES

# Every commit of a fixture, of each step, gets one fixed date with its UTC offset, one fixed
# author and committer, and each fixture one object format. So its hashes depend on the table, the
# date, the identity, and the object format, and a run gives the hashes of the last, whatever the
# clock, TZ, GIT_DEFAULT_HASH, the identity the caller exports, or the caller's global and system
# git config, which git leaves out of every command below. A short hash stands in the output; one
# that holds a part of a value of its case would fail the leak check on the runs of that second
# only. BASE is the hash of the base commit of every fixture under that date and that identity.
FIXED_DATE=2001-02-03T04:05:06+01:00
FIXED_NAME=test FIXED_EMAIL=test@example.invalid
BASE=2e833e6af411f669e135dead68d243f42817b8fb
export GIT_AUTHOR_DATE="$FIXED_DATE" GIT_COMMITTER_DATE="$FIXED_DATE"
# The pin: no global or system config, such as a commit.gpgSign, reaches a fixture. The
# GIT_CONFIG_COUNT of the library still sets its value for every command.
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1

# An identity the environment names wins over any git config. The fixtures are built
# under one of other values, as a caller may export, so that a commit made without the pin shows.
export GIT_AUTHOR_NAME=caller GIT_AUTHOR_EMAIL=caller@example.invalid
export GIT_COMMITTER_NAME=caller GIT_COMMITTER_EMAIL=caller@example.invalid

# A caller's global or system git config may sign each commit, with no key at hand. The fixtures
# are built under a HOME whose .gitconfig does so, and whose signing program does not exist, and
# that file is the system config as well, so that a commit made without either half of the pin
# fails.
export HOME="$work/home-caller" GIT_CONFIG_SYSTEM="$work/home-caller/.gitconfig"
mkdir -p "$HOME"
printf '[commit]\n\tgpgSign = true\n[gpg]\n\tprogram = %s\n' "$work/no-gpg" > "$HOME/.gitconfig"

# fixture_fault <dir> <what> — stop the self-test with exit 2, naming the fixture, the case of the
# table that builds it, and what failed: a case would read another tree than its row names.
fixture_fault() {
  local of=""
  [[ -z "${case_name-}" ]] || of=" of the case '$case_name'"
  echo "fixture ${1##*/}$of: its $2" >&2
  exit 2
}

# git_in <dir> <args...> — a git command that builds the fixture; one that fails is a fault.
git_in() {
  local dir="$1"
  shift
  git -C "$dir" "$@" || fixture_fault "$dir" "'git $*' failed"
}

# commit_in <dir> <args...> — git commit in the fixture, quiet, as the fixed author and committer.
# A commit that fails is a fault of the fixture: a subject would read another commit, or none.
commit_in() {
  local dir="$1"
  shift
  GIT_AUTHOR_NAME="$FIXED_NAME" GIT_AUTHOR_EMAIL="$FIXED_EMAIL" \
    GIT_COMMITTER_NAME="$FIXED_NAME" GIT_COMMITTER_EMAIL="$FIXED_EMAIL" \
    git -C "$dir" commit -q "$@" || fixture_fault "$dir" "commit failed"
}

# repo <name> — a git repository with the branch main of one commit, which holds base.txt, and
# the branch 'work' off it, checked out; printed as its path. A caller exits 2 where it fails.
repo() {
  local dir="$work/$1"
  mkdir -p "$dir"
  git_in "${dir:?}" init -q -b main --object-format=sha1
  echo base > "$dir/base.txt"
  git_in "$dir" add base.txt
  commit_in "$dir" -m base
  git_in "$dir" switch -q -c work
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

# hashes <dir> — the short hashes of the commits of a fixture, as the output gives them, each with
# the '..' of a range on either side, one a line.
hashes() { git -C "$1" log --all --format=..%h..; }

# cause <hashes> <value...> — where a hash of the text holds a run of five characters of a value,
# or a shorter value whole, as the leak check reads them, a message that names that hash as the
# cause: a fault of the fixture, not of the sensor. Nothing, and status 1, where none does.
cause() {
  local h text="$1"
  shift
  for h in $text; do
    if leaks "$h" "$@"; then
      echo "the hash $h of the fixture holds a part of a value: a fault of the fixture, not of" \
        "the sensor; FIXED_DATE needs another date"
      return 0
    fi
  done
  return 1
}

# expectation <dir> <output> <expectation> — whether the output meets one expectation of the case
# case_name. A subject HEAD or HEAD~<n> that names no commit of the fixture exits 2.
expectation() {
  local dir="$1" out="$2" field="$3" n part hash
  local -a parts
  if [[ "$field" =~ ^lines\ ([0-9]+)$ ]]; then
    n="$(grep -cv '^[[:space:]]*$' <<< "$out")"
    [[ "$n" == "${BASH_REMATCH[1]}" ]]
    return
  fi
  mapfile -t parts <<< "${field// @ /$'\n'}"
  field="${parts[0]}"
  for part in "${parts[@]:1}"; do
    if [[ "$part" =~ ^HEAD(~[0-9]+)?$ ]]; then
      hash="$(git -C "$dir" rev-parse -q --verify --short "$part")" || {
        echo "case '$case_name': the subject '$part' names no commit of its fixture" >&2
        exit 2
      }
      part="$hash"
    fi
    field+=" @ $part"
  done
  table_holds "$out" "$field"
}

# build <step> — one step of the tree of the case case_name, the line $line of the table, on its
# fixture $d: the list, the variables, the values, and the fixture's git commands. The merge of
# the step conflict fails by design; it stops on the conflict, which leaves base.txt unmerged.
build() {
  local verb="${1%% *}" arg="${1#* }"
  case "$verb" in
    list) printf '%s\n' "$arg" >> "$list"; values+=("$arg"); env=("SCOUT_PRIVATE_VALUES=$list") ;;
    comment) printf '%s\n' "${arg//\\s/ }" >> "$list"; env=("SCOUT_PRIVATE_VALUES=$list") ;;
    empty) env=("SCOUT_PRIVATE_VALUES=") ;;
    missing) env=("SCOUT_PRIVATE_VALUES=$work/lists/case-$i/none") ;;
    homelist)
      mkdir -p "$home/.config/scout"
      printf '%s\n' "$arg" >> "$home/.config/scout/private-values"; values+=("$arg") ;;
    stage) write "$d" "${arg%% *}" "${arg#* }"; git_in "$d" add -- "${arg%% *}" ;;
    commit)
      write "$d" "${arg%% *}" "${arg#* }"; git_in "$d" add -- "${arg%% *}"
      commit_in "$d" -m work ;;
    edit) write "$d" "${arg%% *}" "${arg#* }" ;;
    message) commit_in "$d" --allow-empty -m "$(printf '%b' "$arg")" ;;
    config) git_in "$d" config "${arg%% *}" "${arg#* }" ;;
    touch) : > "$d/$arg"; git_in "$d" add -- "$arg" ;;
    merge)
      git_in "$d" switch -q -c side main; write "$d" side.txt side; git_in "$d" add side.txt
      commit_in "$d" -m side; git_in "$d" switch -q work
      git -C "$d" merge -q --no-ff --no-commit side > /dev/null 2>&1 \
        || fixture_fault "$d" "'git merge -q --no-ff --no-commit side' failed"
      write "$d" "${arg%% *}" "${arg#* }"; git_in "$d" add -- "${arg%% *}"
      commit_in "$d" -m merge ;;
    conflict)
      git_in "$d" switch -q -c side; write "$d" base.txt theirs; commit_in "$d" -am side
      git_in "$d" switch -q work; write "$d" base.txt ours; commit_in "$d" -am ours
      git -C "$d" merge -q side > /dev/null 2>&1
      [[ -n "$(git -C "$d" ls-files -u -- base.txt)" ]] \
        || fixture_fault "$d" "'git merge -q side' did not stop on the conflict in base.txt"
      write "$d" base.txt "$arg" ;;
    *) echo "fixture table: unknown step '$1' in: $line" >&2; exit 2 ;;
  esac
}

# The cases of the table.
i=0
while IFS= read -r line; do
  table_row "$line" "^[!a-z].* \\| .+ \\| .+$" || continue
  i=$((i + 1))
  want="${line%% | *}" rest="${line#* | }"
  case_name="${rest%% | *}" tree="${rest#* | }"
  d="$(repo "case-$i")" || exit 2
  list="$work/lists/case-$i/values" home="$work/homes/case-$i"
  mkdir -p "${list%/*}" "$home"
  env=(-u SCOUT_PRIVATE_VALUES) values=()
  while IFS= read -r step; do build "$step"; done <<< "${tree//; /$'\n'}"
  out="$(cd "$d" && env "${env[@]}" HOME="$home" bash "$SENSOR" --root "$d" 2>&1)"; rc=$?
  ok=1
  [[ "$rc" == 0 ]] || ok=0
  mapfile -t fields <<< "${want// & /$'\n'}"
  for field in "${fields[@]}"; do expectation "$d" "$out" "$field" || ok=0; done
  if ((${#values[@]})); then
    if why="$(cause "$(hashes "$d")" "${values[@]}")"; then
      ok=0
      echo "FAIL: $case_name — $why" >&2
    elif leaks "$out" "${values[@]}"; then
      ok=0
      echo "FAIL: $case_name — the output holds a part of a value" >&2
    fi
  fi
  if ((ok)); then
    passed=$((passed + 1))
  else
    failed=$((failed + 1))
    echo "FAIL: $case_name (expected exit 0 with '$want', exit $rc)" >&2
    printf '    %s\n' "$out" >&2
  fi
done < "$TABLE"
unset case_name
check "the table holds cases" test "$i" -gt 0
dates="$(for c in "$work"/case-*; do
  git -C "$c" log --all --format='%ad %cd' --date=iso-strict
done | sort -u)"
check "every commit of every fixture holds the fixed date" \
  test "$dates" == "$FIXED_DATE $FIXED_DATE"
people="$(for c in "$work"/case-*; do git -C "$c" log --all --format='%an <%ae> %cn <%ce>'; done \
  | sort -u)"
check "every commit of every fixture holds the fixed author and committer" \
  test "$people" == "$FIXED_NAME <$FIXED_EMAIL> $FIXED_NAME <$FIXED_EMAIL>"
# The base commit, built under a TZ east of UTC, with SHA-256 as git's default, and under the
# identity of the caller's stand-in, has the hash BASE names: neither the day, the zone, git's
# default format, nor the identity a caller exports changes the hashes.
built="$(export TZ=XYZ-13:45 GIT_DEFAULT_HASH=sha256; d="$(repo constant)" || exit 2
  git -C "$d" rev-parse main)" || exit 2
check "the base commit of a fixture has the constant hash" test "$built" == "$BASE"
check "the library's core.autocrlf reaches a fixture under the pin" \
  test "$(git -C "$work/constant" config core.autocrlf)" == false
# The leak check reads the hashes in the output: it finds the part of the MAC in the range of the
# red run. The hash check names such a hash as the cause, and none in a range clear of it.
mac=0e:5f:a2:c4:9b:71
check "the leak check finds a part of the MAC in a range of short hashes" \
  leaks "(the staged and unstaged changes and 2e5a2c4..2e5a2c4)" "$mac"
check "the hash check names a hash that holds a part of the MAC as the cause" \
  output_holds "$(cause 2e5a2c4..2e5a2c4 "$mac")" "hash 2e5a2c4..2e5a2c4 of the fixture"
check "the hash check names no hash clear of the MAC" test -z "$(cause 9300e7c..9300e7c "$mac")"

# A fixture commit that fails, here the base commit of a fixture under the caller's signing
# config, stops the self-test with exit 2 and names the fixture, not the table.
out="$( (export GIT_CONFIG_GLOBAL="$HOME/.gitconfig"; repo own-signed) 2>&1)"; rc=$?
check "a fixture commit that fails exits 2" test "$rc" -eq 2
check "a fixture commit that fails names the fixture and its commit" \
  output_holds "$out" "fixture own-signed: its commit failed"
check "a fixture commit that fails does not blame the table" \
  test "${out/fixture table:/}" == "$out"
# A subject HEAD~<n> that names no commit of the fixture stops the self-test with exit 2 and names
# the case and the subject, before the field is read as one of the table.
d="$(repo own-subject)" || exit 2
out="$( (case_name="a made-up case"; expectation "$d" "" "private/list:unnamed @ HEAD~1") 2>&1)"
rc=$?
check "a subject that names no commit exits 2" test "$rc" -eq 2
check "a subject that names no commit names the case and the subject" \
  output_holds "$out" "case 'a made-up case': the subject 'HEAD~1' names no commit of its fixture"
check "a subject that names no commit does not blame the table" \
  test "${out/fixture table:/}" == "$out"

# broken <pattern> <command...> — the command, in a subshell where each git command whose
# arguments, with a space on either side, match the glob pattern fails and does nothing; its
# output and its errors.
broken() {
  local pattern="$1"
  shift
  # shellcheck disable=SC2053,SC2317,SC2329 # the pattern is a glob; the command calls git
  ( git() { [[ " $* " != $pattern ]] || return 1; command git "$@"; }; "$@" ) 2>&1
}

# fault <name> <message> <output> <exit code> — a fixture command that failed exits 2, its output
# holds the message, which names the fixture, the case, and the command, and blames no table.
fault() {
  check "$1 exits 2" test "$4" -eq 2
  check "$1 names the fixture and the command" output_holds "$3" "$2"
  check "$1 does not blame the table" test "${3/fixture table:/}" == "$3"
}

# A git command that builds a fixture, other than its commit, that fails stops the self-test with
# exit 2, and names the fixture, the case of the table that builds it, and the command.
out="$(broken '* switch *' repo own-switch)"; rc=$?
fault "a fixture whose switch fails" "fixture own-switch: its 'git switch -q -c work' failed" \
  "$out" "$rc"
out="$(broken '* init *' repo own-init)"; rc=$?
fault "a fixture whose init fails" \
  "fixture own-init: its 'git init -q -b main --object-format=sha1' failed" "$out" "$rc"
case_name="a made-up case"
d="$(repo own-stage)" || exit 2
mkdir -p "$d/.git/info"
echo ignored.txt >> "$d/.git/info/exclude"
out="$(build "stage ignored.txt x" 2>&1)"; rc=$?
fault "a step stage whose add fails" \
  "fixture own-stage of the case 'a made-up case': its 'git add -- ignored.txt' failed" \
  "$out" "$rc"
d="$(repo own-config)" || exit 2
out="$(build "config nodot x" 2>&1)"; rc=$?
fault "a step config whose config fails" \
  "fixture own-config of the case 'a made-up case': its 'git config nodot x' failed" "$out" "$rc"
d="$(repo own-merge)" || exit 2
out="$(broken '* merge -q *' build "merge m.txt x")"; rc=$?
fault "a step merge whose merge fails" "fixture own-merge of the case 'a made-up case': its \
'git merge -q --no-ff --no-commit side' failed" "$out" "$rc"
# The merge of the step conflict that stops on its conflict is no fault; one that does not is.
d="$(repo own-conflict)" || exit 2
out="$(build "conflict settled" 2>&1)"; rc=$?
check "a step conflict whose merge stops on the conflict goes on${out:+: $out}" test "$rc" -eq 0
check "a step conflict whose merge stops on the conflict writes base.txt" \
  test "$(cat "$d/base.txt")" == settled
d="$(repo own-unmerged)" || exit 2
out="$(broken '* merge -q *' build "conflict settled")"; rc=$?
fault "a step conflict whose merge fails otherwise" "fixture own-unmerged of the case \
'a made-up case': its 'git merge -q side' did not stop on the conflict in base.txt" "$out" "$rc"
unset case_name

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

d="$(repo args)" || exit 2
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
# search_copy <dir> — a git repository at the dir with the files of those paths as this one
# tracks them. A git init that fails stops the self-test with exit 2 and names the copy.
search_copy() {
  mkdir -p "$1"
  git_in "$1" init -q -b main
  (cd "$ROOT" && git ls-files -z -- nuc.toml scripts .github .claude .agents docs/plan \
    | tar --null -T - -cf -) | tar -xf - -C "$1"
}
out="$(broken '* init *' search_copy "$work/own-copy")"; rc=$?
fault "a copy of the search whose init fails" "fixture own-copy: its 'git init -q -b main' failed" \
  "$out" "$rc"
copy="$work/copy"
search_copy "$copy"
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
