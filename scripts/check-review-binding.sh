#!/usr/bin/env bash
#
# Check: the review binding (DEV-review-binding-as-declared-check; each clause below is its own).
#
# Fails a pull request whose hand-off commit no longer binds its head. It runs
# 'nuc sense review-binding' on the branch the pull request goes into and on its head, prints the
# report as the sensor gave it, and reads it line by line:
# - the reviewed base is not the merge base of the head with that branch: fails, naming both
#   (clause 2);
# - no commit since the base has the reviewed tree: fails (clause 3);
# - a commit that changes the tree after the reviewed tree: named, and failed unless the message of
#   the hand-off commit names it by a prefix of its hash of seven characters or more (clause 4);
# - the head is no hand-off commit: fails, and names each commit after a hand-off commit below the
#   head (clause 5);
# - a merge between the base and the head, or a commit of ADR text with another path: printed
#   with the report, not failed (clause 6).
# A line of the report it does not know, an exit of the sensor other than 0, and a missing nuc
# fail (clause 8).
#
# It reads a pull request only in CI, where CI=true and the gate step hands it PULL_REQUEST=true,
# the branch the pull request goes into in INTO, its base in BASE, and its head in HEAD_SHA; it
# fails there when one of them is empty. A run of CI with PULL_REQUEST=false, and every run outside
# CI, the git hooks and a local nuc gate among them, says so in one line and passes (clause 7). A
# run of CI that hands no PULL_REQUEST of true or false fails, since it may be a pull request's
# (clause 8).
#
# Usage:
#     CI=true PULL_REQUEST=true INTO=<branch> BASE=<sha> HEAD_SHA=<sha> \
#       scripts/check-review-binding.sh [--root <dir>]
# Exit code 0 when the hand-off binds the head or the run reads no pull request, 1 otherwise, and
# 2 on an argument it does not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/root.sh"
usage="scripts/check-review-binding.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

name="Review binding check"
adr="DEV-review-binding-as-declared-check"
# clause <n> — the citation of a clause of the ADR.
clause() { printf '%s §%s' "$adr" "$1"; }
if [[ "${CI:-}" != true ]]; then
  echo "$name: reads no pull request outside CI — passed ($(clause 7))."
  exit 0
fi
case "${PULL_REQUEST:-}" in
  false) echo "$name: this run of CI reads no pull request — passed ($(clause 7))."; exit 0 ;;
  true) ;;
  *)
    echo "$name: this run of CI hands no PULL_REQUEST of true or false" \
      "— failed ($(clause 8))." >&2
    exit 1
    ;;
esac
for var in INTO BASE HEAD_SHA; do
  if [[ -z "${!var:-}" ]]; then
    echo "$name: this run of CI on a pull request hands no $var — failed ($(clause 8))." >&2
    exit 1
  fi
done
if ! command -v nuc > /dev/null; then
  echo "$name: nuc is not on PATH, so no report can be read — failed ($(clause 8))." >&2
  exit 1
fi
# shellcheck disable=SC2153 # INTO is the gate step's
into="$INTO"
git rev-parse -q --verify "origin/$INTO^{commit}" > /dev/null && into="origin/$INTO"
if ! head="$(git rev-parse -q --verify "$HEAD_SHA^{commit}")"; then
  echo "$name: the head $HEAD_SHA is no commit of this repository — failed ($(clause 8))." >&2
  exit 1
fi

report="$(nuc sense review-binding "$into" "$head" 2>&1)"; rc=$?
printf '%s\n' "$report"
if ((rc != 0)); then
  echo "$name: the sensor exited $rc — failed ($(clause 8))." >&2
  exit 1
fi

failed=0
# fail <clause number> <words...> — one line of the verdict that fails the check.
fail() { echo "$name: ${*:2} ($(clause "$1"))." >&2; failed=1; }

# named <commit> <message> — whether the message names the commit by a prefix of its hash of
# seven characters or more.
named() {
  local full word
  local -a words
  full="$(git rev-parse "$1^{commit}")"
  mapfile -t words < <(grep -owE '[0-9a-f]{7,40}' <<< "$2")
  for word in "${words[@]}"; do
    [[ "$full" == "$word"* ]] && return 0
  done
  return 1
}

# The lines of the report nuc 0.16.14 prints: its verdict, each opening with $s, and the findings
# below it, each opening with '  - ' and its commits indented by four spaces.
h='([0-9a-f]{7,40})'
s='^Review binding sensor: '
since="${s}[0-9]+ commits? since $h, "
finding="^  - the hand-off commit $h: "
bound="(${s}the hand-off commit $h binds the review at the head,"
bound+="|${since}bound only by the hand-off commit ${h}[.;])"
unbound="(${since}(with no hand-off commit of their own|bound only by a hand-off commit with)"
unbound+="|${s}no commit since $h )"
adr_text="${s}[0-9]+ commits? mixing ADR text with other paths"
base_moved="${finding}the review saw the base $h, but the head stands on $h "
tree_lost="${finding}no commit since the base has the reviewed tree $h "
after="${finding}the review saw $h; these commits change the tree after it"
merges='^  - [0-9]+ merges? between the base and the head'
handoff="" block="" message=""
while IFS= read -r line; do
  if [[ "$line" =~ $bound ]]; then
    handoff="${BASH_REMATCH[2]}${BASH_REMATCH[4]}" block=""
  elif [[ "$line" =~ $unbound ]]; then
    block=""
  elif [[ "$line" =~ $adr_text ]]; then
    block=adr
  elif [[ "$line" =~ $base_moved ]]; then
    handoff="${handoff:-${BASH_REMATCH[1]}}" block=""
    fail 2 "the reviewed base ${BASH_REMATCH[2]} is not the actual base ${BASH_REMATCH[3]}," \
      "the merge base of the head with $INTO — only a review of the whole branch binds"
  elif [[ "$line" =~ $tree_lost ]]; then
    handoff="${handoff:-${BASH_REMATCH[1]}}" block=""
    fail 3 "no commit since the base has the reviewed tree ${BASH_REMATCH[2]}" \
      "— only a review of the whole branch binds"
  elif [[ "$line" =~ $after ]]; then
    handoff="${handoff:-${BASH_REMATCH[1]}}" block=after
    message="$(git log -1 --format=%B "${BASH_REMATCH[1]}")"
  elif [[ "$line" =~ $merges ]]; then
    block=merge
  elif [[ "$block" == after && "$line" =~ ^\ {4}$h\ (.*)$ ]] \
    && git rev-parse -q --verify "${BASH_REMATCH[1]}^{commit}" > /dev/null; then
    if named "${BASH_REMATCH[1]}" "$message"; then
      echo "$name: ${BASH_REMATCH[1]} changes the tree after the reviewed tree, and the hand-off" \
        "names it; the one who merges judges its case ($(clause 4))."
    else
      fail 4 "${BASH_REMATCH[1]} ${BASH_REMATCH[2]} changes the tree after the reviewed tree," \
        "and the hand-off does not name it by its hash"
    fi
  elif [[ "$block" == after && "$line" =~ ^\ {4}[^\ ].*\ \|\ +(Bin|[0-9]+) ]] \
    || [[ "$block" == after && "$line" =~ ^\ {4}[0-9]+\ files?\ changed ]] \
    || [[ "$block" == merge && "$line" =~ ^\ {4}$h\  ]] \
    || [[ "$block" == adr && "$line" =~ ^\ \ -\ $h\  ]]; then
    : # a line of the diffstat after the commits, or a commit of a merge or an ADR finding
  else
    fail 8 "a line of the report it does not know: '$line'"
  fi
done <<< "$report"

if [[ -z "$handoff" ]]; then
  fail 5 "the head ${head:0:7} carries no Reviewed-tree: and Reviewed-base: trailers," \
    "and no hand-off commit stands below it"
elif [[ "$(git rev-parse "$handoff^{commit}")" != "$head" ]]; then
  fail 5 "the head ${head:0:7} carries no Reviewed-tree: and Reviewed-base: trailers;" \
    "these commits follow the hand-off commit $handoff:" \
    "$(git log --format='%h %s' "$handoff..$head" | paste -sd ';' | sed 's/;/; /g')"
fi
if ((failed)); then
  echo "$name failed: the hand-off does not bind the head ${head:0:7} of the pull request." >&2
  exit 1
fi
echo "$name passed: the hand-off commit $handoff binds the head of the pull request into $INTO."
