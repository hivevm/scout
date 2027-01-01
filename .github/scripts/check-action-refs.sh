#!/usr/bin/env bash
#
# Check: action references (SEC-action-references-by-nuc-sense).
#
# The project references every action of its workflows by its major version tag and lets
# Dependabot raise it. A table of nuc.toml runs 'nuc sense action-refs --require major-tag' for
# the form and for Dependabot's entry. This check fails on an action whose owner is neither
# 'actions', GitHub's own, nor 'hivevm', the organization that owns this repository: another
# owner joins by an ADR. A local action './…' and a container 'docker://…' name no owner and are
# skipped; a quote before a reference is dropped. A root without .github/workflows/ has nothing to
# read and passes with a line that says so.
#
# Usage:
#     .github/scripts/check-action-refs.sh [--root <dir>]
# Exit code 0 when every action is of an allowed owner, 1 otherwise, and 2 on an argument it does
# not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../scripts/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../scripts/lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=../../scripts/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../scripts/lib/root.sh"
usage=".github/scripts/check-action-refs.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

if [[ ! -d .github/workflows ]]; then
  echo "No .github/workflows/ — the action references check has nothing to read."
  exit 0
fi

# The owners: GitHub's own and the organization that owns this repository.
allowed="actions hivevm"
strangers=0
while IFS= read -r hit; do
  ref="${hit#*uses:}"
  ref="${ref#"${ref%%[![:space:]]*}"}"
  ref="${ref#[\"\']}"
  [[ "$ref" == ./* || "$ref" == docker://* ]] && continue
  owner="${ref%%/*}"
  [[ " $allowed " == *" $owner "* ]] && continue
  echo "Action references check: ${hit%%:*}: the owner '$owner' is neither of: $allowed" \
    "— an ADR decides its reference first (SEC-action-references-by-nuc-sense)." >&2
  strangers=$((strangers + 1))
done < <(grep -rnE '^[[:space:]]*(-[[:space:]]*)?uses:' .github/workflows/ 2>/dev/null)
((strangers == 0)) || exit 1
echo "Action references check passed: every action of .github/workflows/ is of: $allowed."
