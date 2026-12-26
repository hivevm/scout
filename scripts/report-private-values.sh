#!/usr/bin/env bash
#
# Sensor: private values of the maintainer's devices (AGENTS.md §7, SECURITY.md).
#
# Counts the places where a value of a list the maintainer keeps outside the tree stands, before
# it leaves the machine:
#
#   1. the lines the staged changes and the unstaged changes of tracked files add, a conflicted
#      file's included;
#   2. the lines each commit of the range adds, a merge's own resolution included, and each line
#      of its message;
#   3. each path such a change or commit adds or changes, where the path itself holds a value.
#
# A binary file is read as text, so a value inside a recording is found by its line.
#
# The list is the file the environment variable SCOUT_PRIVATE_VALUES names, one value a line; a
# blank line and one whose first character after any blanks is '#' are none. The sensor has no
# default path and never looks under HOME: where the variable is unset or empty it says in one
# line that no list is named and reads nothing, and so does every session's run and CI, where no
# script, prompt, or step sets it. A path where no file is, or a list without a value, it reports
# the same way. The maintainer names the list for one run only, never in a shell start file
# (CONTRIBUTING.md, Private values).
#
# It compares each value as a fixed string, without regard to ASCII case; a letter outside ASCII
# matches at least as it is written, and in any case where awk folds it. A value that is a MAC
# address in one of its four forms, with colons, with hyphens, with dots in groups of four, or
# without separators, is looked for in each of them. A finding names the file and line, or the
# commit and the line of its message, and the line of the list whose value stands there; a path
# that holds a value is named by its scope or commit, never printed. The output never holds a
# value or a part of one: no line of a change is printed, and git's standard error is dropped.
# A line that holds several values is one place.
# A sensor that fails nothing (NUC-checks-run-by-nuc §4); a decision may make it a check, through
# a proposed SEC- ADR.
#
# Pure bash + git + awk. Usage:
#     scripts/report-private-values.sh [--root <dir>] [base [head]]
# It reads the repository it lives in; --root names another, as its self-test does with each
# fixture. Without a head it reads the staged and unstaged changes and the range from the base to
# HEAD; with one, the range to that head alone. Without a base, the merge base of the head with
# origin/main, else main, is used. Exit code 0 always, a finding's included, but 2 on an argument
# it does not read, a root that is no directory, or, with a list, a base or head that does not
# resolve.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=lib/git.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/git.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/report-private-values.sh [--root <dir>] [base [head]]"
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

# The patterns, one '<line of the list><TAB><pattern>' a line, held in memory alone: the value as
# it stands and, for a MAC address, its other three forms. awk lowers each pattern as it reads it
# and each line it compares with the same tolower, so both sides fold alike on every awk: ASCII
# letters in any case, and a letter outside ASCII at least as it is written.
patterns=""
n=0
while IFS= read -r value || [[ -n "$value" ]]; do
  n=$((n + 1))
  value="${value%$'\r'}"
  value="${value#"${value%%[![:space:]]*}"}" value="${value%"${value##*[![:space:]]}"}"
  [[ -z "$value" || "$value" == '#'* ]] && continue
  patterns+="$n"$'\t'"$value"$'\n'
  mac="${value,,}" hex="${mac//[:.-]/}"
  if [[ "$hex" =~ ^[0-9a-f]{12}$ && ( "$mac" == "$hex" || "$mac" =~ ^([0-9a-f]{2}[:-]){5}[0-9a-f]{2}$ \
        || "$mac" =~ ^[0-9a-f]{4}\.[0-9a-f]{4}\.[0-9a-f]{4}$ ) ]]; then
    for form in "${hex:0:2}:${hex:2:2}:${hex:4:2}:${hex:6:2}:${hex:8:2}:${hex:10:2}" \
                "${hex:0:2}-${hex:2:2}-${hex:4:2}-${hex:6:2}-${hex:8:2}-${hex:10:2}" \
                "${hex:0:4}.${hex:4:4}.${hex:8:4}" "$hex"; do
      [[ "$form" == "$mac" ]] || patterns+="$n"$'\t'"$form"$'\n'
    done
  fi
done < "$list"
unset value mac hex form
if [[ -z "$patterns" ]]; then
  echo "$name: the list names no value, so there is nothing to look for. [private/list:empty]"
  exit 0
fi

# in_diff <where> <key> — the places of a diff with no context, read on the standard input, where a
# value stands: each added line, by its file and line in the new version, and each path of a file
# header that holds one. <where> opens each finding, <key> closes it. The path is taken from the
# 'diff --git a/<path> b/<path>' or 'diff --cc <path>' line, which every file has, with or without
# hunks, and unquoted where git quotes it. A hunk ends at the first line that does not start with
# its columns of ' ', '+', and '-', so an added line that starts with '++' is no file header, and a
# combined diff of a merge or a conflict is read by its columns as a plain one is.
in_diff() {
  awk -v where="$1" -v key_line="$2" '
    FNR == NR { split($0, f, "\t"); np++; idx[np] = f[1]; pat[np] = tolower(substr($0, length(f[1]) + 2)); next }
    function hit(text,   i, t) {
      t = tolower(text)
      for (i = 1; i <= np; i++) if (index(t, pat[i])) return idx[i]
      return 0
    }
    function unquote(q,   s, i, c, e) {
      if (substr(q, 1, 1) != "\"") return q
      s = ""
      for (i = 2; i < length(q); i++) {
        c = substr(q, i, 1)
        if (c != "\\") { s = s c; continue }
        e = substr(q, ++i, 1)
        if (e ~ /[0-7]/) { s = s sprintf("%c", substr(q, i, 1) * 64 + substr(q, i + 1, 1) * 8 + substr(q, i + 2, 1)); i += 2 }
        else if (e == "t") s = s "\t"
        else if (e == "n") s = s "\n"
        else if (e == "r") s = s "\r"
        else if (e == "a") s = s "\a"
        else if (e == "b") s = s "\b"
        else if (e == "f") s = s "\f"
        else if (e == "v") s = s "\v"
        else s = s e
      }
      return s
    }
    function header(text,   rest, file, v) {
      if (text ~ /^diff --git /) {
        rest = substr(text, 12); file = unquote(substr(rest, 1, (length(rest) - 1) / 2)); sub(/^a\//, "", file)
      } else {
        rest = text; sub(/^diff --[a-z]+ /, "", rest); file = unquote(rest)
      }
      shown = file; gsub(/[[:cntrl:]]/, "?", shown)
      if ((v = hit(file))) {
        shown = "(a path withheld)"
        printf "  - %s a path that holds the value of line %d of the list [private/value:path]\n", where, v
      }
    }
    function in_hunk(text,   c) {
      c = substr(text, 1, cols)
      return cols > 0 && length(c) == cols && gsub(/[-+ ]/, "", c) == cols
    }
    in_hunk($0) {
      c = substr($0, 1, cols)
      if (index(c, "-")) next
      if (index(c, "+") && (v = hit(substr($0, cols + 1)))) printf "  - %s %s:%d, the value of line %d of the list [private/value:%s]\n", where, shown, line, v, key_line
      line++
      next
    }
    /^\\/ && cols > 0 { next }
    /^@@+ / {
      cols = index($0, " ") - 2
      split($0, h, " "); p = h[cols + 2]; sub(/^\+/, "", p); line = p + 0
      next
    }
    { cols = 0 }
    /^diff --(git|cc|combined) / { header($0) }
  ' <(printf '%s' "$patterns") -
}

# in_message <where> — each line of a message, read on the standard input, where a value stands.
in_message() {
  awk -v where="$1" '
    FNR == NR { split($0, f, "\t"); np++; idx[np] = f[1]; pat[np] = tolower(substr($0, length(f[1]) + 2)); next }
    {
      t = tolower($0)
      for (i = 1; i <= np; i++) if (index(t, pat[i])) {
        printf "  - %s message line %d, the value of line %d of the list [private/value:message]\n", where, FNR, idx[i]
        break
      }
    }
  ' <(printf '%s' "$patterns") -
}

# The diff options fix what a user's git settings would change: the prefixes, the quoting of
# paths, relative paths, text conversion, binary files, and renames. A deleted file adds nothing.
# git's standard error is dropped, since its warnings name paths, and a path can hold a value.
diff_args=(-U0 --no-color --no-ext-diff --no-textconv --no-relative --no-renames --text --diff-filter=d
  --src-prefix=a/ --dst-prefix=b/)
findings=""
read_range=1
resolve_change "$name" "${1:-}" "${2:-}" > /dev/null || read_range=0
what=()
if ((CHANGE_WORKTREE)); then
  findings+="$(git -c core.quotePath=false diff --cached "${diff_args[@]}" 2> /dev/null | in_diff staged staged)"$'\n'
  findings+="$(git -c core.quotePath=false diff "${diff_args[@]}" 2> /dev/null | in_diff unstaged unstaged)"$'\n'
  what+=("the staged and unstaged changes")
fi
if ((read_range)); then
  while IFS= read -r c; do
    short="$(git rev-parse --short "$c")"
    findings+="$(git -c core.quotePath=false diff-tree --root -r --cc --no-commit-id "${diff_args[@]}" "$c" 2> /dev/null \
      | in_diff "commit $short" commit)"$'\n'
    findings+="$(git log -1 --format=%B "$c" 2> /dev/null | in_message "commit $short")"$'\n'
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
