#!/usr/bin/env bash
#
# Secret scan of the repository by gitleaks (SEC-secret-scan-as-declared-check).
#
# Runs gitleaks with the configuration .gitleaks.toml at the root, which extends gitleaks' default
# rules with the credentials of this domain, three times:
#
#   1. over every commit of the history, so a push carries no secret in any commit it adds;
#   2. over the staged changes;
#   3. over the unstaged changes of tracked files.
#
# A file git does not track is read once it is staged or committed. Each finding is printed with
# its secret redacted, and any finding fails the check. Without gitleaks on PATH the check skips
# with a notice outside CI; in a CI run (CI=true) a missing gitleaks is an error.
#
# Usage:
#     scripts/check-secrets.sh [--root <dir>]
# Exit code 0 when no scan finds a secret, 1 otherwise, and 2 on an argument it does not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/check-secrets.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

if ! command -v gitleaks > /dev/null 2>&1; then
  if [[ "${CI:-}" == "true" ]]; then
    echo "gitleaks is not installed — the secret scan cannot run in CI." >&2
    exit 1
  fi
  echo "gitleaks is not installed — the secret scan skipped (CI enforces it)."
  exit 0
fi

config=()
[[ -f .gitleaks.toml ]] && config=(--config .gitleaks.toml)

found=0
for mode in history --staged --pre-commit; do
  args=(git --no-banner --no-color --redact --verbose --log-level warn "${config[@]}")
  [[ "$mode" == history ]] || args+=("$mode")
  if ! gitleaks "${args[@]}" . 2>&1; then
    echo "Secret scan FAILED: gitleaks found a secret (${mode#--})." >&2
    found=1
  fi
done
((found)) && exit 1
echo "Secret scan passed: no secret in the history, the staged, or the unstaged changes."
