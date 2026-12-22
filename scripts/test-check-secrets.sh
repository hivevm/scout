#!/usr/bin/env bash
#
# Self-test of scripts/check-secrets.sh.
#
# Each case writes a fixture repository with the project's .gitleaks.toml, plants a credential or
# a placeholder in it, and runs the check against it. A credential of this domain fails the check
# wherever it stands, in a commit, staged, or changed; the placeholder REDACTED and a clean
# repository pass. The fake credentials are built at run time, so this file carries none.
#
# Verifies: SEC-secret-scanning
# Inputs: scripts/check-secrets.sh .gitleaks.toml scripts/lib/
#
# Usage:
#     scripts/test-check-secrets.sh
# Exit code 0 when every case passes, 1 otherwise. Without gitleaks on PATH it skips with a
# notice outside CI, and fails in a CI run (CI=true).

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/selftest.sh"
CHECK="$ROOT/scripts/check-secrets.sh"

if ! command -v gitleaks > /dev/null 2>&1; then
  if [[ "${CI:-}" == "true" ]]; then
    echo "gitleaks is not installed — the secret scan self-test cannot run in CI." >&2
    exit 1
  fi
  echo "gitleaks is not installed — the secret scan self-test skipped (CI enforces it)."
  exit 0
fi

# repo <name> — a fixture repository with the project's configuration in its first commit,
# printed as its path.
repo() {
  local dir="$work/$1"
  mkdir -p "$dir"
  git -C "$dir" init -q
  git -C "$dir" config user.name "Self-test"
  git -C "$dir" config user.email "self-test@example.invalid"
  cp "$ROOT/.gitleaks.toml" "$dir/.gitleaks.toml"
  git -C "$dir" add .gitleaks.toml
  git -C "$dir" commit -qm "configuration"
  echo "$dir"
}

# passes <dir> / fails <dir> — the check's exit code on the fixture.
# shellcheck disable=SC2317,SC2329 # run by check
passes() { fixture "$1"; bash "$CHECK" --root "$1" > /dev/null 2>&1; }
# shellcheck disable=SC2317,SC2329 # run by check
fails() { fixture "$1"; bash "$CHECK" --root "$1" > /dev/null 2>&1; (($? == 1)); }

# The fake credentials, assembled so that no line of this file holds one.
fake_comm="c0mm$(printf "unity")-Xy7$(printf "q")"
fake_key="Pr1v$(printf 'Pass')-9k2$(printf 'Lm')"
fake_token="ghp_$(printf '%s' 'aB3dE5gH7jK9mN1pQ3sT5vX7zA9cE1gI3kM5')"

d="$(repo clean)"
printf 'description = "core switch"\n' > "$d/device.toml"
git -C "$d" add device.toml && git -C "$d" commit -qm "device"
check "a repository without a secret passes" passes "$d"

d="$(repo placeholder)"
printf 'community = "REDACTED"\nauth_key = "REDACTED"\n' > "$d/walk.toml"
git -C "$d" add walk.toml && git -C "$d" commit -qm "walk"
check "the placeholder REDACTED passes" passes "$d"

d="$(repo committed)"
printf 'community = "%s"\n' "$fake_comm" > "$d/walk.toml"
git -C "$d" add walk.toml && git -C "$d" commit -qm "walk"
check "an SNMP community in a commit fails" fails "$d"

d="$(repo removed)"
printf 'community = "%s"\n' "$fake_comm" > "$d/walk.toml"
git -C "$d" add walk.toml && git -C "$d" commit -qm "walk"
git -C "$d" rm -q walk.toml && git -C "$d" commit -qm "remove"
check "an SNMP community removed in a later commit still fails" fails "$d"

d="$(repo staged)"
printf '%s_key: %s\n' priv "$fake_key" > "$d/v3.yaml"
git -C "$d" add v3.yaml
check "a staged SNMPv3 key fails" fails "$d"

d="$(repo changed)"
printf 'name = "lab"\n' > "$d/creds.toml"
git -C "$d" add creds.toml && git -C "$d" commit -qm "creds"
printf 'name = "lab"\nssh_password = "%s"\n' "$fake_key" > "$d/creds.toml"
check "a device password in an unstaged change fails" fails "$d"

d="$(repo token)"
printf 'GITHUB_TOKEN=%s\n' "$fake_token" > "$d/ci.env.sample"
git -C "$d" add ci.env.sample && git -C "$d" commit -qm "sample"
check "a provider token of the default rules fails" fails "$d"

summary "Secret scan self-test"
