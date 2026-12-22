#!/usr/bin/env bash
#
# Check: action references (SEC-action-references).
#
# The project references every action of its workflows by its major version tag and lets
# Dependabot raise it. This check runs the sensor scripts/host/github/sensor-action-refs.sh with
# '--require major-tag', which fails on every 'uses:' line outside that form, on a reference that
# is no release, on a 'docker://' image without a tag, and on a .github/dependabot.yml without a
# 'github-actions' entry.
#
# Usage:
#     scripts/host/github/check-action-refs.sh [--root <dir>]
# Exit code 0 when every reference is a major tag, 1 otherwise, and 2 on an argument it does not
# read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=../../lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../lib/root.sh"
usage="scripts/host/github/check-action-refs.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

bash "$(dirname "${BASH_SOURCE[0]}")/sensor-action-refs.sh" --root "$ROOT" --require major-tag
