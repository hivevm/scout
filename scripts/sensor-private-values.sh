#!/usr/bin/env bash
#
# Sensor: private values of the maintainer's devices (AGENTS.md §7, SECURITY.md).
#
# Counts the places where a value of a list the maintainer keeps outside the tree stands, before
# it leaves the machine:
#
#   1. the lines the staged changes and the unstaged changes of tracked files add;
#   2. the lines each commit of the range adds, and each line of its message;
#   3. each path such a change or commit adds, where the path itself holds a value.
#
# The list is the file the environment variable SCOUT_PRIVATE_VALUES names, one value a line; a
# blank line and one whose first character after any blanks is '#' are none. The sensor has no
# default path and never looks under HOME: where the variable is unset or empty it says in one
# line that no list is named and reads nothing, and so does every session's run and CI, where no
# script, prompt, or step sets it. A path where no file is, or a list without a value, it reports
# the same way. The maintainer sets the variable in his own shell (CONTRIBUTING.md, Private
# values).
#
# It compares each value as a fixed string, without regard to ASCII case. A value that is a MAC
# address in one of its four forms, with colons, with hyphens, with dots in groups of four, or
# without separators, is looked for in each of them. A finding names the file and line, or the
# commit and the line of its message, and the line of the list whose value stands there; a path
# that holds a value is named by its commit, never printed. The output never holds a value or a
# part of one: no line of a change is printed. A line that holds several values is one place.
# A sensor that fails nothing (NUC-checks-are-bash §4); a decision may make it a check, through
# a proposed SEC- ADR.
#
# Pure bash + git + awk. Usage:
#     scripts/sensor-private-values.sh [--root <dir>] [base [head]]
# It reads the repository it lives in; --root names another, as its self-test does with each
# fixture. Without a head it reads the staged and unstaged changes and the range from the base to
# HEAD; with one, the range to that head alone. Without a base, the merge base of the head with
# origin/main, else main, is used; CI passes the pull request's base. Exit code 0 always, a
# finding's included, but 2 on an argument it does not read, a root that is no directory, or, with
# a list, a base or head that does not resolve.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=lib/git.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/git.sh"

# shellcheck source-path=SCRIPTDIR source=lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/root.sh"
usage="scripts/sensor-private-values.sh [--root <dir>] [base [head]]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
set -- "${ARGS[@]}"
rest_args "${BASH_SOURCE[0]}" "$usage" 2 "$@"

name="Private values sensor"
list="${SCOUT_PRIVATE_VALUES:-}"
if [[ -z "$list" ]]; then
  echo "$name: no list is named, so none was read — the variable SCOUT_PRIVATE_VALUES is unset or empty, as in every session's run and in CI. [private/list:unnamed]"
  exit 0
fi
if [[ ! -f "$list" || ! -r "$list" ]]; then
  echo "$name: the variable SCOUT_PRIVATE_VALUES names no file that can be read, so no list was read. [private/list:absent]"
  exit 0
fi

# The patterns, one '<line of the list><TAB><pattern>' a line in lower case, held in memory alone:
# the value as it stands and, for a MAC address, its other three forms.
patterns=""
n=0
while IFS= read -r value || [[ -n "$value" ]]; do
  n=$((n + 1))
  value="${value%$'\r'}"
  value="${value#"${value%%[![:space:]]*}"}" value="${value%"${value##*[![:space:]]}"}"
  [[ -z "$value" || "$value" == '#'* ]] && continue
  value="${value,,}"
  patterns+="$n"$'\t'"$value"$'\n'
  hex="${value//[:.-]/}"
  if [[ "$hex" =~ ^[0-9a-f]{12}$ && ( "$value" == "$hex" || "$value" =~ ^([0-9a-f]{2}[:-]){5}[0-9a-f]{2}$ \
        || "$value" =~ ^[0-9a-f]{4}\.[0-9a-f]{4}\.[0-9a-f]{4}$ ) ]]; then
    for form in "${hex:0:2}:${hex:2:2}:${hex:4:2}:${hex:6:2}:${hex:8:2}:${hex:10:2}" \
                "${hex:0:2}-${hex:2:2}-${hex:4:2}-${hex:6:2}-${hex:8:2}-${hex:10:2}" \
                "${hex:0:4}.${hex:4:4}.${hex:8:4}" "$hex"; do
      [[ "$form" == "$value" ]] || patterns+="$n"$'\t'"$form"$'\n'
    done
  fi
done < "$list"
unset value hex form
if [[ -z "$patterns" ]]; then
  echo "$name: the list names no value, so there is nothing to look for. [private/list:empty]"
  exit 0
fi

# in_diff <where> — the places of a unified diff with no context, read on the standard input,
# where a value stands: each added line, by its file and line in the new version, and each new
# path that holds one. <where> opens each finding. A hunk is read by its counts, so an added line
# that starts with '++' is no file header.
in_diff() {
  awk -v where="$1" -v key_line="$2" '
    FNR == NR { split($0, f, "\t"); np++; idx[np] = f[1]; pat[np] = substr($0, length(f[1]) + 2); next }
    function hit(text,   i, t) {
      t = tolower(text)
      for (i = 1; i <= np; i++) if (index(t, pat[i])) return idx[i]
      return 0
    }
    left > 0 {
      c = substr($0, 1, 1)
      if (c == "-") { left_old--; left = left_old + left_new; next }
      if (c == "+") {
        left_new--; left = left_old + left_new
        if ((v = hit(substr($0, 2)))) printf "  - %s %s:%d, the value of line %d of the list [private/value:%s]\n", where, shown, line, v, key_line
        line++
      }
      next
    }
    /^diff --git / { path_seen = 0; next }
    /^\+\+\+ / {
      file = substr($0, 5); sub(/\t$/, "", file); sub(/^b\//, "", file); shown = file
      if (file != "/dev/null" && (v = hit(file))) {
        shown = "(a path withheld)"
        printf "  - %s a path that holds the value of line %d of the list [private/value:path]\n", where, v
      }
      next
    }
    /^@@ / {
      split($0, h, " ")
      o = h[2]; sub(/^-/, "", o); left_old = (o ~ /,/) ? substr(o, index(o, ",") + 1) + 0 : 1
      p = h[3]; sub(/^\+/, "", p); line = p + 0; left_new = (p ~ /,/) ? substr(p, index(p, ",") + 1) + 0 : 1
      left = left_old + left_new
      next
    }
  ' <(printf '%s' "$patterns") -
}

# in_message <where> — each line of a message, read on the standard input, where a value stands.
in_message() {
  awk -v where="$1" '
    FNR == NR { split($0, f, "\t"); np++; idx[np] = f[1]; pat[np] = substr($0, length(f[1]) + 2); next }
    {
      t = tolower($0)
      for (i = 1; i <= np; i++) if (index(t, pat[i])) {
        printf "  - %s message line %d, the value of line %d of the list [private/value:message]\n", where, FNR, idx[i]
        break
      }
    }
  ' <(printf '%s' "$patterns") -
}

diff_args=(-c core.quotePath=false)
findings=""
read_range=1
resolve_change "$name" "${1:-}" "${2:-}" > /dev/null || read_range=0
what=()
if ((CHANGE_WORKTREE)); then
  findings+="$(git "${diff_args[@]}" diff --cached -U0 --no-color --no-ext-diff --no-renames | in_diff staged staged)"$'\n'
  findings+="$(git "${diff_args[@]}" diff -U0 --no-color --no-ext-diff --no-renames | in_diff unstaged unstaged)"$'\n'
  what+=("the staged and unstaged changes")
fi
if ((read_range)); then
  while IFS= read -r c; do
    short="$(git rev-parse --short "$c")"
    findings+="$(git "${diff_args[@]}" diff-tree --root -r -p -U0 --no-color --no-ext-diff --no-renames --no-commit-id "$c" \
      | in_diff "commit $short" commit)"$'\n'
    findings+="$(git log -1 --format=%B "$c" | in_message "commit $short")"$'\n'
  done < <(git rev-list --reverse "$CHANGE_BASE..$CHANGE_HEAD")
  what+=("$(git rev-parse --short "$CHANGE_BASE")..$(git rev-parse --short "$CHANGE_HEAD")")
fi
unset patterns

findings="$(grep -v '^[[:space:]]*$' <<< "$findings")"
scope="$(printf '%s' "${what[0]:-nothing}"; ((${#what[@]} > 1)) && printf ' and %s' "${what[@]:1}")"
if [[ -z "$findings" ]]; then
  echo "$name ($scope): nothing to report — no value of the list stands there."
  exit 0
fi
count="$(grep -c . <<< "$findings")"
echo "$name ($scope): $count place(s) hold a value of the list; the values are not printed — remove each before it leaves the machine:"
printf '%s\n' "$findings"
exit 0
