#!/usr/bin/env bash
#
# Self-test of scripts/check-review-binding.sh.
#
# Each case of a pull request builds a fixture repository: 'main' with one commit, a branch 'work'
# with two commits on it, and a hand-off commit at its head whose trailers name the tree of the
# second and the base. The case changes the fixture, runs the check on it as the gate step of CI
# runs it, with nuc's sensor on PATH, and asserts the exit code and the lines of the check's own
# verdict: a moved base fails and names both bases; a binding head passes; a commit after the
# reviewed tree fails where the hand-off does not name it by a prefix of seven characters of its
# hash, and passes where it does; no commit of the reviewed tree fails; a head without a hand-off
# commit fails, and one above a hand-off commit names the commits after it; a merge on the branch
# and a commit of ADR text with another path pass, and the report the check prints names them. The
# other cases need no fixture of a pull request: a run outside CI, and one of CI on no pull
# request, pass with one line; a run of CI on a pull request without a base, a head, the branch it
# goes into, or PULL_REQUEST fails, and so do a missing nuc, a sensor that exits other than 0, and
# a report the check does not know.
#
# Verifies: DEV-review-binding-as-declared-check NUC-checks-run-by-nuc
#
# Usage:
#     scripts/test-check-review-binding.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/selftest.sh"
CHECK="$ROOT/scripts/check-review-binding.sh"

# git_in <args...> — git in the fixture $REPO, as a fixed author.
git_in() {
  fixture "$REPO"
  git -C "$REPO" -c user.name=fixture -c user.email=fixture@example.invalid \
    -c commit.gpgsign=false "$@"
}
# commit <file> <message> — a commit that adds the file.
commit() { echo "$1" > "$REPO/$1"; git_in add -A; git_in commit -q -m "$2"; }
# handoff <body> — a hand-off commit with an empty diff and the trailers of the review.
handoff() {
  git_in commit -q --allow-empty -m "docs(handoff): the change" -m "$1" \
    -m "Reviewed-tree: $TREE"$'\n'"Reviewed-base: $REVIEWED"
}
# repo <name> — the fixture $REPO of a reviewed branch 'work', checked out, its hand-off at the
# head; $REVIEWED is its base and $TREE the reviewed tree.
repo() {
  REPO="$work/$1"
  mkdir -p "$REPO"
  git -C "$REPO" init -q -b main
  printf 'minimum = "0.16.14"\nrules = []\n' > "$REPO/nuc.toml"
  commit a "feat: a"
  REVIEWED="$(git_in rev-parse HEAD)"
  git_in checkout -q -b work
  commit x "feat: x"
  commit y "feat: y"
  TREE="$(git_in rev-parse 'HEAD^{tree}')"
  handoff "The change."
}
# short <rev> — the first seven characters of the commit's hash.
short() { local full; full="$(git_in rev-parse "$1")"; echo "${full:0:7}"; }

# run [<VAR>=<value>...] — run the check on $REPO as CI runs it on the pull request of 'work'
# into 'main', with the variables given on top; sets OUT and RC.
run() {
  OUT="$(env -u CI -u PULL_REQUEST -u INTO -u BASE -u HEAD_SHA CI=true PULL_REQUEST=true \
    INTO=main BASE="$(git_in rev-parse main)" HEAD_SHA="$(git_in rev-parse HEAD)" "$@" \
    bash "$CHECK" --root "$REPO" 2>&1)"
  RC=$?
}
# shellcheck disable=SC2317,SC2329 # run by check
passes() { ((RC == 0)) && [[ "$OUT" == *"Review binding check passed"* ]]; }
# shellcheck disable=SC2317,SC2329 # run by check
fails_naming() { ((RC == 1)) && [[ "$OUT" == *"Review binding check: "*"$1"* ]]; }
# shellcheck disable=SC2317,SC2329 # run by check
passes_naming() { passes && [[ "$OUT" == *"Review binding check: "*"$1"* ]]; }
# shellcheck disable=SC2317,SC2329 # run by check
passes_printing() { passes && [[ "$OUT" == *"$1"* ]]; }
# shellcheck disable=SC2317,SC2329 # run by check
passes_with_one_line() { ((RC == 0)) && [[ -n "$OUT" && "$OUT" != *$'\n'* ]]; }

repo moved
git_in checkout -q main
commit m "feat: m"
git_in checkout -q work
git_in rebase -q main
run
check "a moved base fails and names the reviewed base and the actual one" fails_naming \
  "reviewed base ${REVIEWED:0:7} is not the actual base $(short main)"

repo bound
run
check "a head that keeps the reviewed tree and base passes" passes

repo unnamed
commit z "fix: z"
fix="$(short HEAD)"
handoff "The fix after the review: none named."
run
check "a commit after the reviewed tree that the hand-off does not name fails and names it" \
  fails_naming "$fix fix: z changes the tree after the reviewed tree"

repo named
commit z "fix: z"
fix="$(short HEAD)"
handoff "The fix after the review: $fix takes the reviewer's wording."
run
check "a commit after the reviewed tree that the hand-off names passes and names it" \
  passes_naming "$fix changes the tree after the reviewed tree, and the hand-off names it"

repo six
commit z "fix: z"
fix="$(short HEAD)"
handoff "The fix after the review: ${fix:0:6} takes the reviewer's wording."
run
check "a prefix of six characters names no commit" fails_naming \
  "changes the tree after the reviewed tree, and the hand-off does not name it"

repo middle
commit z "fix: z"
full="$(git_in rev-parse HEAD)"
handoff "The fix after the review: ${full:1:7} takes the reviewer's wording."
run
check "seven characters from the middle of a hash name no commit" fails_naming \
  "changes the tree after the reviewed tree, and the hand-off does not name it"

repo lost
TREE=0123456789abcdef0123456789abcdef01234567
handoff "The change."
run
check "a branch without a commit of the reviewed tree fails" fails_naming \
  "no commit since the base has the reviewed tree 0123456 — only a review of the whole branch \
binds (DEV-review-binding-as-declared-check §3)"

repo none
git_in reset -q --hard HEAD~1
run
check "a head without a hand-off commit fails" fails_naming \
  "carries no Reviewed-tree: and Reviewed-base: trailers, and no hand-off commit"

repo above
git_in commit -q --allow-empty -m "chore: after the hand-off"
run
check "a head above a hand-off commit fails and names the commits after it" fails_naming \
  "these commits follow the hand-off commit $(short HEAD~1): $(short HEAD) chore: after"

repo merge
git_in checkout -q -b side main
commit s "feat: s"
git_in checkout -q work
git_in reset -q --hard HEAD~1
git_in merge -q --no-edit side
TREE="$(git_in rev-parse 'HEAD^{tree}')"
handoff "The change."
run
check "a merge on the branch is printed and passes" \
  passes_printing "1 merge between the base and the head"

repo adr
git_in reset -q --hard HEAD~1
mkdir -p "$REPO/docs/adr"
echo "text" > "$REPO/docs/adr/DEV-a.md"
commit q "docs: an ADR and another path"
TREE="$(git_in rev-parse 'HEAD^{tree}')"
handoff "The change."
run
check "a commit of ADR text with another path is printed and passes" \
  passes_printing "1 commit mixing ADR text with other paths"

repo plain
OUT="$(env -u CI -u PULL_REQUEST bash "$CHECK" --root "$REPO" 2>&1)"; RC=$?
check "a run outside CI passes with one line" passes_with_one_line
run PULL_REQUEST=false
check "a run of CI on no pull request passes with one line" passes_with_one_line
run HEAD_SHA=
check "a run of CI on a pull request without a head fails" fails_naming "hands no HEAD_SHA"
run BASE=
check "a run of CI on a pull request without a base fails" fails_naming "hands no BASE"
run INTO=
check "a run of CI on a pull request without the branch it goes into fails" fails_naming \
  "hands no INTO"
run PULL_REQUEST=
check "a run of CI without PULL_REQUEST fails" fails_naming "hands no PULL_REQUEST"
run PATH="$(path_without nuc)"
check "a run without nuc fails" fails_naming "nuc is not on PATH"

stub="$work/stub"
mkdir -p "$stub"
# shellcheck disable=SC2016 # the stub expands them
printf '%s\n' '#!/usr/bin/env bash' \
  'echo "${NUC_STUB_REPORT:-Review binding sensor: ${NUC_STUB_LINE:-}}"' \
  'exit "${NUC_STUB_RC:-0}"' > "$stub/nuc"
chmod +x "$stub/nuc"
run PATH="$stub:$PATH" NUC_STUB_LINE="a verdict of a later release."
check "a report it cannot read fails" fails_naming \
  "a line of the report it does not know: 'Review binding sensor: a verdict of a later release.'"
hand="$(short HEAD)"
run PATH="$stub:$PATH" NUC_STUB_REPORT="Review binding sensor: 4 commits since ${REVIEWED:0:7}, \
bound only by the hand-off commit $hand; 1 finding below.
  - the hand-off commit $hand: the review saw ${TREE:0:7}; these commits change the tree after it:
    commit 0123456 fix: z
    z | 1 +
    1 file changed, 1 insertion(+)"
check "a commit of a finding in a form it does not know fails" fails_naming \
  "a line of the report it does not know: '    commit 0123456 fix: z'"
run PATH="$stub:$PATH" NUC_STUB_RC=2
check "a sensor that exits other than 0 fails" fails_naming "the sensor exited 2"
# shellcheck disable=SC2016 # the inner shell expands them
check "an argument it does not read exits 2" \
  bash -c '"$0" --root "$1" --unknown > /dev/null 2>&1; (($? == 2))' "$CHECK" "$REPO"

summary "Review binding check self-test"
