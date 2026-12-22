#!/usr/bin/env bash
#
# Check: action references (SEC-action-references).
#
# The project references every action of its workflows by its major version tag and lets
# Dependabot raise it. This check runs the sensor scripts/host/github/sensor-action-refs.sh with
# '--require major-tag', which fails on every 'uses:' line outside that form, on a reference that
# is no release, on a 'docker://' image without a tag, and on a .github/dependabot.yml without a
# 'github-actions' entry. It also fails on an action whose owner is neither 'actions', GitHub's
# own, nor 'hivevm', the organization that owns this repository: another owner joins by an ADR.
#
# Usage:
#     scripts/host/github/check-action-refs.sh [--root <dir>]
# Exit code 0 when every reference is a major tag of an allowed owner, 1 otherwise, and 2 on an
# argument it does not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=../../lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../lib/root.sh"
usage="scripts/host/github/check-action-refs.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"


rc=0
bash "$(dirname "${BASH_SOURCE[0]}")/sensor-action-refs.sh" --root "$ROOT" --require major-tag || rc=$?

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
  echo "Action references check: ${hit%%:*}: the owner '$owner' is neither of: $allowed — an ADR decides its reference first (SEC-action-references)." >&2
  strangers=$((strangers + 1))
done < <(grep -rnE '^[[:space:]]*(-[[:space:]]*)?uses:' .github/workflows/ 2>/dev/null)
((strangers == 0)) || rc=1
exit "$rc"
