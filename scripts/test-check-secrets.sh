#!/usr/bin/env bash
#
# Self-test of scripts/check-secrets.sh.
#
# Each case writes a fixture repository with the project's .gitleaks.toml, plants a credential, the
# redaction marker, or code that names a credential, and runs the check against it. A credential
# of this domain fails the check wherever it stands, in a commit, staged, or changed, and the
# failure names its file. The redaction marker REDACTED, a field of the code, and a clean
# repository pass. A fixture without .gitleaks.toml holds the check to gitleaks' default rules.
# A config that GITLEAKS_CONFIG names or GITLEAKS_CONFIG_TOML holds, and that misses a
# credential of this domain, does not hide it: the check passes .gitleaks.toml as --config,
# which wins. The self-test reads neither variable from its caller: it unsets both before its
# first case, and runs itself once under each, set to a config with no rule, and passes.
# Without gitleaks the check skips outside CI and fails in CI. The fake credentials are built at
# run time, so this file carries none.
#
# Verifies: SEC-secret-scan-as-declared-check
#
# Usage:
#     scripts/test-check-secrets.sh
# Exit code 0 when every case passes, 1 otherwise. Without gitleaks on PATH it skips with a
# notice outside CI, and fails in a CI run (CI=true).

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
CHECK="$ROOT/scripts/check-secrets.sh"

# The caller's config would reach every case.
unset GITLEAKS_CONFIG GITLEAKS_CONFIG_TOML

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

# commit <dir> <file> <content> — write the file and commit it.
commit() {
  printf '%s\n' "$3" > "$1/$2"
  git -C "$1" add "$2" && git -C "$1" commit -qm "$2"
}

# shellcheck disable=SC2317,SC2329 # run by check
passes() { fixture "$1"; bash "$CHECK" --root "$1" > /dev/null 2>&1; }
# shellcheck disable=SC2317,SC2329 # run by check
fails() { fixture "$1"; bash "$CHECK" --root "$1" > /dev/null 2>&1; (($? == 1)); }
# shellcheck disable=SC2317,SC2329 # run by check
fails_naming() {
  local out rc
  fixture "$1"; out="$(bash "$CHECK" --root "$1" 2>&1)"; rc=$?
  ((rc == 1)) && [[ "$out" == *"$2"* ]]
}
# with <variable> <value> <command> [<arg>...] — run the command with the variable exported for
# it alone, in a subshell, so that it reaches no other case.
# shellcheck disable=SC2317,SC2329 # run by check
with() { (export "$1=$2"; "${@:3}"); }
# misses <dir> <config> — gitleaks, with the config as --config, finds nothing in the fixture.
# shellcheck disable=SC2317,SC2329 # run by check
misses() {
  fixture "$1"
  gitleaks git --no-banner --no-color --log-level error --config "$2" "$1" > /dev/null 2>&1
}

# The fake credentials, assembled so that no line of this file holds one.
fake_api="scout_$(printf "%s" "Zq3kP9xW2mB7vN4cR8tY1hJ6gF5dS0aL")$(printf "%s" "eUoIwQpEr-_")"
fake_comm="c0mm$(printf "unity")-Xy7$(printf "q")"
fake_key="Pr1v$(printf 'Pass')-9k2$(printf 'Lm')"
fake_token="ghp_$(printf '%s' 'aB3dE5gH7jK9mN1pQ3sT5vX7zA9cE1gI3kM5')"
key_c="comm""unity"
key_p="pass""word"

d="$(repo clean)"
commit "$d" device.toml 'description = "core switch"'
check "a repository without a secret passes" passes "$d"

d="$(repo marker)"
commit "$d" walk.toml "$key_c = \"REDACTED\"
auth_key = \"REDACTED\""
check "the redaction marker REDACTED passes" passes "$d"

d="$(repo code)"
commit "$d" lib.rs "pub struct Target {
    pub $key_c: String,
    pub auth_key: Vec<u8>,
}
fn load() -> Result<(), E> { let $key_p = read_env(\"X\")?; Ok(()) }"
check "fields and variables of the code that name a credential pass" passes "$d"

d="$(repo committed)"
commit "$d" walk.toml "$key_c = \"$fake_comm\""
check "an SNMP community in a commit fails and names its file" fails_naming "$d" "walk.toml"

d="$(repo removed)"
commit "$d" walk.toml "$key_c = \"$fake_comm\""
git -C "$d" rm -q walk.toml && git -C "$d" commit -qm "remove"
check "an SNMP community removed in a later commit still fails" fails "$d"

d="$(repo unquoted)"
commit "$d" walk.yaml "$key_c: $fake_comm"
check "an unquoted SNMP community in data fails" fails "$d"

d="$(repo json)"
commit "$d" device.json "{\"$key_c\": \"$fake_comm\"}"
check "an SNMP community under a quoted JSON key fails" fails "$d"

d="$(repo staged)"
printf '%s_key: %s\n' priv "$fake_key" > "$d/v3.yaml"
git -C "$d" add v3.yaml
check "a staged SNMPv3 key fails" fails "$d"

d="$(repo changed)"
commit "$d" creds.toml 'name = "lab"'
printf 'name = "lab"\nssh_%s = "%s"\n' "$key_p" "$fake_key" > "$d/creds.toml"
check "a device password in an unstaged change fails" fails "$d"

d="$(repo api)"
commit "$d" notes.md "The first administrator: $fake_api"
check "a token of the Scout API in prose fails" fails "$d"

d="$(repo token)"
commit "$d" ci.env.sample "GITHUB_TOKEN=$fake_token"
check "a provider token of the default rules fails" fails "$d"

# Without .gitleaks.toml the check runs gitleaks on its default rules, with no --config.
d="$(repo noconfig)"
git -C "$d" rm -q .gitleaks.toml && git -C "$d" commit -qm "no configuration"
commit "$d" device.toml 'description = "core switch"'
check "a repository without .gitleaks.toml and without a secret passes" passes "$d"
commit "$d" ci.env.sample "GITHUB_TOKEN=$fake_token"
check "a provider token without .gitleaks.toml fails and names its file" \
  fails_naming "$d" "ci.env.sample"

# A config of the caller's, named by GITLEAKS_CONFIG or held in GITLEAKS_CONFIG_TOML, that has
# gitleaks' default rules alone and so misses the SNMP community: the check's --config wins.
defaults="$work/defaults.toml"
printf '[extend]\nuseDefault = true\n' > "$defaults"
d="$(repo caller)"
commit "$d" walk.toml "$key_c = \"$fake_comm\""
check "the caller's config with the default rules alone misses the SNMP community" \
  misses "$d" "$defaults"
check "an SNMP community fails and names its file under GITLEAKS_CONFIG" \
  with GITLEAKS_CONFIG "$defaults" fails_naming "$d" "walk.toml"
check "an SNMP community fails and names its file under GITLEAKS_CONFIG_TOML" \
  with GITLEAKS_CONFIG_TOML "$(cat "$defaults")" fails_naming "$d" "walk.toml"

# Without gitleaks on PATH: a notice outside CI, an error in CI.
d="$(repo notool)"
bare="/usr/bin:/bin"
out="$(PATH="$bare" CI=false bash "$CHECK" --root "$d" 2>&1)"; rc=$?
check "without gitleaks the check skips with a notice outside CI" \
  test "$rc" -eq 0 -a -n "$(grep -F 'secret scan skipped' <<< "$out")"
PATH="$bare" CI=true bash "$CHECK" --root "$d" > /dev/null 2>&1; rc=$?
check "without gitleaks the check fails in CI" test "$rc" -eq 1

# A caller's config with no rule, under either variable: the self-test reads neither and passes.
# shellcheck disable=SC2317,SC2329 # run by check
itself() { SECRETS_SELFTEST_INNER=1 bash "${BASH_SOURCE[0]}" > /dev/null; }
# SECRETS_SELFTEST_INNER marks the run this self-test starts of itself, which starts none.
if [[ -z "${SECRETS_SELFTEST_INNER:-}" ]]; then
  norule="$work/norule.toml"
  printf 'title = "no rule"\n' > "$norule"
  check "the self-test passes under a caller's GITLEAKS_CONFIG with no rule" \
    with GITLEAKS_CONFIG "$norule" itself
  check "the self-test passes under a caller's GITLEAKS_CONFIG_TOML with no rule" \
    with GITLEAKS_CONFIG_TOML "$(cat "$norule")" itself
fi

summary "Secret scan self-test"
