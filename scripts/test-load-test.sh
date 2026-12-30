#!/usr/bin/env bash
#
# Self-test of scripts/load-test.sh.
#
# The cases run the load test on a fixture root whose target/release/ holds stubs of 'scout' and
# 'simulator', with stubs of 'cargo', 'curl', and 'grep' first on PATH. The stub of curl answers
# the API as the server would and logs each call; the stub census counts one observation more after
# the second run, and grows the database by 100 bytes. So the cases decide, without building or
# querying anything. The runs are run-1 and run-2, and the stub of scout logs the prune after each,
# of 12.5 and 56.25 ms, and the derivation after it, of 0.034 and 78 ms:
#
#   - that it defines the scope over the devices' range, adds the community 'FAKE_public' to it,
#     and starts two runs;
#   - that the report names the duration, the devices per second, the time of the prune after each
#     run and of the derivation after it, the observations stored, the size of the database, and
#     the growth from run 1 to run 2, by kind, each row of its table aligned;
#   - that it stops the processes it started, and removes its work directory unless --work names
#     one;
#   - that it passes --endpoints to the simulator where LOAD_TEST_ENDPOINTS is set, and only there;
#   - that it waits for the line of the prune after each run, where the server logs it late;
#   - that a run whose API does not answer fails it at the deadline, as curl gives up on each call,
#     and that a list of the devices or the links that gets no answer fails it;
#   - that a run whose 'scout serve' ended fails it at once, not at the deadline;
#   - that a simulator or a 'scout serve' that wrote its line and ended between the read of its
#     log and the look at it counts as started, where a stub of grep forces that order;
#   - that a simulator that ended without its line fails it at once, not at the bound of a case;
#   - that a step the API refuses, a run that does not complete within the deadline, a prune
#     after a run that failed or whose line does not come within the deadline, a derivation after
#     it that failed, in one scope or as a whole, and a limit of open files too low for the devices
#     fail it, and an argument it does not read exits 2;
#   - that it reads --devices, --seed, and --snmp-port in base 10, and refuses with exit 2 a value
#     beyond its range before anything starts, a value that would wrap included.
#
# Verifies: NUC-checks-run-by-nuc
#
# Usage:
#     scripts/test-load-test.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
SCRIPT="$ROOT/scripts/load-test.sh"
# The cases without the variable run without it, whatever the caller's environment sets.
unset LOAD_TEST_ENDPOINTS
# The v2c community the load test adds, an obvious fake.
fake="FAKE_public"

stub="$work/stub"
mkdir -p "$stub"
cat > "$stub/cargo" <<'EOF'
#!/usr/bin/env bash
exit 0
EOF
cat > "$stub/curl" <<'EOF'
#!/usr/bin/env bash
method="" body="" url="" limit=""
while (($#)); do
  case "$1" in
    -X) method="$2"; shift 2 ;;
    --max-time) limit="$2"; shift 2 ;;
    --data-binary) body="$2"; shift 2 ;;
    -H | -w) shift 2 ;;
    -*) shift ;;
    *) url="$1"; shift ;;
  esac
done
path="/${url#*/api/v1/}"
echo "$method $path $body" >> "$STUB_LOG"
answer() { printf '%s\n%s' "$2" "$1"; }
# No answer to the path STUB_NO_ANSWER names: curl gives up at the limit the call sets, with its
# line and its exit code 28, or never.
if [[ -n "${STUB_NO_ANSWER:-}" && "$path" == "$STUB_NO_ANSWER" ]]; then
  [[ -n "$limit" ]] || exec sleep 600
  echo "curl: (28) Operation timed out after ${limit}000 milliseconds with 0 bytes received" >&2
  exit 28
fi
case "$method $path" in
  "PUT /scopes/load") answer 200 '{"name":"load"}' ;;
  "POST /credentials") answer 201 '{"name":"load-v2c"}' ;;
  "POST /runs")
    n=$(($(cat "$STUB_LOG.runs" 2>/dev/null || echo 0) + 1))
    echo "$n" > "$STUB_LOG.runs"
    if [[ -n "${STUB_REFUSE_RUN:-}" ]]; then answer 409 '{"error":"refused"}'
    else answer 202 "{\"id\":\"run-$n\",\"state\":\"running\"}"; fi ;;
  "GET /runs/run-"*)
    run="\"id\":\"${path#/runs/}\",\"scope\":\"load\",\"credentials_not_opened\":[]"
    if [[ -n "${STUB_RUNNING:-}" ]]; then
      answer 200 "{\"done\":[],\"failed\":[],\"open\":[\"127.1.0.1\"],$run,\"state\":\"running\"}"
    else
      failed='{"fault":"target","reason":"timeout","step":"system","target":"127.1.0.3"}'
      done='"done":["127.1.0.1","127.1.0.2"]'
      answer 200 "{$done,\"failed\":[$failed],\"open\":[],$run,\"state\":\"completed\"}"
    fi ;;
  "GET /devices?limit=1") answer 200 '{"items":[{"id":"d1"}],"limit":1,"offset":0,"total":3}' ;;
  "GET /links?limit=1") answer 200 '{"items":[{"state":"confirmed"}],"limit":1,"offset":0,"total":6}' ;;
  *) answer 404 '{"error":"no route"}' ;;
esac
EOF
# The first read of a log for the pattern STUB_MISSES names is answered as empty, and only once
# the process whose pid STUB_ENDED holds wrote its line and ended: the order of a process that
# ends between the read of its log and the look at it. Every other call goes to the real grep.
cat > "$stub/grep" <<'EOF'
#!/usr/bin/env bash
real=/usr/bin/grep
[[ -x "$real" ]] || real=/bin/grep
if [[ -n "${STUB_MISSES:-}" && "$1" == -m1 && "$2" == -e && "$3" == "$STUB_MISSES" &&
  ! -e "$STUB_ENDED.missed" ]]; then
  : > "$STUB_ENDED.missed"
  until [[ -s "$STUB_ENDED" ]] && ! kill -0 "$(cat "$STUB_ENDED")" 2>/dev/null; do sleep 0.05; done
  exit 1
fi
exec "$real" "$@"
EOF
chmod +x "$stub/cargo" "$stub/curl" "$stub/grep"
bare="/usr/bin:/bin"

# root <name> — a fixture root with the stub binaries under target/release/, printed as its path.
root() {
  local d="$work/$1"
  mkdir -p "$d/target/release"
  cat > "$d/target/release/scout" <<'EOF'
#!/usr/bin/env bash
case "$1 $2" in
  "key create") : > "$3" ;;
  "token create") head -c 1000 /dev/zero > "$6"; echo "FAKE-token-of-the-stub" ;;
  "serve --config")
    # Ends once it wrote its line, as a server that crashed at once.
    if [[ -n "${STUB_SCOUT_QUITS:-}" ]]; then
      echo "$$" > "$STUB_ENDED"; echo "listening on 127.0.0.1:1"; exit 0
    fi
    echo "listening on 127.0.0.1:1"
    # Ends once the run was started, as a server that crashed during the run.
    if [[ -n "${STUB_SCOUT_ENDS:-}" ]]; then
      until grep -q '^POST /runs ' "$STUB_LOG"; do sleep 0.1; done
      echo "scout: the stub ends"; exit 0
    fi
    took() {
      echo "scout: the prune after the run run-1 took 12.500 ms, the derivation after it 0.034 ms"
      echo "scout: the prune after the run run-2 took 56.250 ms, the derivation after it 78.000 ms"
    }
    after="after the prune after the run run-1 failed: store: the store is full"
    case "${STUB_DERIVATION_FAILS:-}" in
      scope) echo "scout: the derivation of the scope load $after" ;;
      whole) echo "scout: the derivation $after" ;;
    esac
    if [[ -n "${STUB_PRUNE_FAILS:-}" ]]; then
      echo "scout: the prune after the run run-1 failed: store: database is locked"
    elif [[ -n "${STUB_LATE_PRUNE_LINE:-}" ]]; then
      # Logged a second after the start, by when the load test waits for the line of the first run.
      (sleep 1; took) &
    elif [[ -z "${STUB_NO_PRUNE_LINE:-}" ]]; then
      took
    fi
    echo "$$" >> "$STUB_PIDS"; exec sleep 300 ;;
esac
EOF
  cat > "$d/target/release/simulator" <<'EOF'
#!/usr/bin/env bash
case "$1" in
  serve)
    echo "simulator $*" >> "$STUB_LOG"
    # Ends without its line, or once it wrote it.
    [[ -n "${STUB_SIMULATOR_SILENT:-}" ]] && exit 1
    if [[ -n "${STUB_SIMULATOR_QUITS:-}" ]]; then
      echo "$$" > "$STUB_ENDED"; echo "serving $3 devices"; exit 0
    fi
    echo "serving $3 devices"; echo "$$" >> "$STUB_PIDS"; exec sleep 300 ;;
  census)
    n=$(($(cat "$STUB_CENSUS" 2>/dev/null || echo 0) + 1))
    echo "$n" > "$STUB_CENSUS"
    head -c 100 /dev/zero >> "$3"
    printf '10 inventory.system/1\n%s topology.neighbor/1\n%s total\n' $((4 + n)) $((14 + n)) ;;
esac
EOF
  chmod +x "$d/target/release/scout" "$d/target/release/simulator"
  echo "$d"
}

# run <root> [args...] — the load test on the root with the stubs; sets out, rc, and calls. The
# bound of 120 s only ends a run that hangs, which exits 124 then.
run() {
  local d="$1"
  shift
  : > "$d.log"; : > "$d.pids"; rm -f "$d.census" "$d.log.runs" "$d.ended" "$d.ended.missed"
  out="$(timeout 120 env -u CARGO_TARGET_DIR STUB_LOG="$d.log" STUB_PIDS="$d.pids" \
    STUB_CENSUS="$d.census" STUB_ENDED="$d.ended" PATH="$stub:$bare" TMPDIR="$work" \
    bash "$SCRIPT" --root "$d" "$@" 2>&1)"
  rc=$?
  calls="$(cat "$d.log")"
}

# stopped <root> — whether every process the stubs started has ended.
# shellcheck disable=SC2317,SC2329 # run by check
stopped() {
  local pid
  while read -r pid; do
    kill -0 "$pid" 2>/dev/null && return 1
  done < "$1.pids"
  return 0
}

# holds <text> — whether the output holds the text.
# shellcheck disable=SC2317,SC2329 # run by check
holds() { grep -qF -- "$1" <<< "$out"; }

d="$(root green)"
run "$d" --devices 3 --snmp-port 16999
check "two completed runs pass" test "$rc" -eq 0
check "the scope covers the devices' range" \
  test -n "$(grep -F 'PUT /scopes/load {"ranges":["127.1.0.1-127.1.0.3"]}' <<< "$calls")"
check "the community FAKE_public joins the scope" \
  test -n "$(grep -F "\"scope\":\"load\",\"community\":\"$fake\"" <<< "$calls")"
check "two runs start" test "$(grep -c '^POST /runs ' <<< "$calls")" -eq 2
check "the report names the duration" holds "duration (s)"
check "the report names the devices per second" holds "devices per second"
check "the report names the time of the prune after each run" \
  test -n "$(grep -E '^prune after \(ms\) +12\.500 +56\.250$' <<< "$out")"
check "the report names the time of the derivation after each prune" \
  test -n "$(grep -E '^derivation after the prune \(ms\) +0\.034 +78\.000$' <<< "$out")"
check "the line of the derivation is named by the prune, not by the run" \
  test -z "$(grep -E '^derivation after \(ms\)' <<< "$out")"
check "every row of the report's table has the same width of the label column" \
  test "$(sed -n '/^Load test:/,/^$/{/^Load test:/d;/^$/d;p}' <<< "$out" |
    awk '{ print length }' | sort -u | wc -l)" -eq 1
check "the report names the observations stored of each run" \
  test -n "$(grep -E '^observations stored +15 +16$' <<< "$out")"
check "the report names the size of the database of each run" \
  test -n "$(grep -E '^database \(bytes\) +1100 +1200$' <<< "$out")"
check "the report names the targets done and failed, and the devices and links listed" \
  test -n "$(grep -E '^targets done +2 +2$' <<< "$out")" -a \
  -n "$(grep -E '^targets failed +1 +1$' <<< "$out")" -a \
  -n "$(grep -E '^devices listed +3 +3$' <<< "$out")" -a -n "$(grep -E '^links listed +6 +6$' <<< "$out")"
check "the report names the growth from run 1 to run 2" \
  holds "Growth from run 1 to run 2: 1 observations, 100 bytes"
check "the growth is named by kind" \
  test -n "$(grep -E '^  topology.neighbor/1 +\+1$' <<< "$out")" -a \
  -n "$(grep -E '^  inventory.system/1 +\+0$' <<< "$out")"
check "the report extrapolates run 1 to 50000 devices, linear and quadratic" \
  test -n "$(grep -E '^Run 1 extrapolated to 50000 devices, linear: [0-9]+\.[0-9] s$' <<< "$out")" -a \
  -n "$(grep -E '^Run 1 extrapolated to 50000 devices, quadratic: [0-9]+\.[0-9] s$' <<< "$out")"
check "the processes it started are stopped" stopped "$d"
check "without LOAD_TEST_ENDPOINTS the simulator is started without --endpoints" \
  test -n "$(grep -F 'simulator serve --devices 3 ' <<< "$calls")" -a \
  -z "$(grep -F -- '--endpoints' <<< "$calls")"
check "the temporary work directory is removed" \
  test -z "$(find "$work" -mindepth 1 -maxdepth 1 -name 'tmp.*' -print -quit)"

d="$(root endpoints)"
LOAD_TEST_ENDPOINTS=2 run "$d" --devices 3
check "a run with LOAD_TEST_ENDPOINTS passes" test "$rc" -eq 0
check "LOAD_TEST_ENDPOINTS is passed to the simulator as --endpoints" \
  test -n "$(grep -E -- '^simulator serve .* --seed 1 --endpoints 2$' <<< "$calls")"
check "the report names the endpoints per device" \
  holds "Load test: 3 devices, seed 1, 2 endpoints each"
LOAD_TEST_ENDPOINTS=0 run "$d" --devices 3
check "LOAD_TEST_ENDPOINTS of 0 is passed as --endpoints 0" \
  test -n "$(grep -E -- '^simulator serve .* --endpoints 0$' <<< "$calls")"
for value in 256 two "" 18446744073709551616; do
  LOAD_TEST_ENDPOINTS="$value" run "$d" --devices 3
  check "LOAD_TEST_ENDPOINTS '$value' exits 2 before anything starts" \
    test "$rc" -eq 2 -a -z "$calls"
done

d="$(root octets)"
run "$d" --devices 300 --work "$work/kept"
check "a range of 300 devices crosses into the next octet" \
  test -n "$(grep -F '"ranges":["127.1.0.1-127.1.1.44"]' <<< "$calls")"
check "a work directory given is kept with the census of each run" \
  test -f "$work/kept/census-1.txt" -a -f "$work/kept/census-2.txt"

d="$(root refused)"
STUB_REFUSE_RUN=1 run "$d" --devices 3
check "a run the API refuses fails the load test" test "$rc" -eq 1
check "the failure names the answer" holds "POST /runs answered 409"
check "the processes are stopped after a failure too" stopped "$d"

d="$(root prune)"
STUB_PRUNE_FAILS=1 run "$d" --devices 3
check "a prune after a run that failed fails the load test" test "$rc" -eq 1
check "the failure names the prune and its error" \
  holds "the prune after run 1: the prune after the run run-1 failed: store: database is locked"
check "the processes are stopped after a failed prune too" stopped "$d"

d="$(root late)"
STUB_LATE_PRUNE_LINE=1 run "$d" --devices 3
check "the load test waits for the line of the prune after each run" test "$rc" -eq 0
check "the report names the time of the prune logged after the run" \
  test -n "$(grep -E '^prune after \(ms\) +12\.500 +56\.250$' <<< "$out")"
check "the report names the time of the derivation logged after the run" \
  test -n "$(grep -E '^derivation after the prune \(ms\) +0\.034 +78\.000$' <<< "$out")"

d="$(root silent)"
STUB_NO_PRUNE_LINE=1 LOAD_TEST_RUN_DEADLINE_S=1 run "$d" --devices 3
check "a prune whose line does not come in time fails the load test" test "$rc" -eq 1
check "the failure names the prune not logged" holds "no prune after run 1 was logged"
check "the processes are stopped after a prune not logged too" stopped "$d"

for whole in scope whole; do
  d="$(root "derivation-$whole")"
  STUB_DERIVATION_FAILS=$whole run "$d" --devices 3
  check "a derivation after a run that failed ($whole) fails the load test" test "$rc" -eq 1
  check "the failure names the derivation and its error ($whole)" \
    holds "the derivation after run 1: the derivation"
  check "the failure names the run of the derivation ($whole)" \
    holds "after the prune after the run run-1 failed: store: the store is full"
  check "the processes are stopped after a failed derivation too ($whole)" stopped "$d"
done

d="$(root running)"
STUB_RUNNING=1 LOAD_TEST_RUN_DEADLINE_S=1 run "$d" --devices 3
check "a run that does not complete in time fails the load test" test "$rc" -eq 1
check "the failure names the deadline" holds "run 1 did not complete within 1 s"
check "the processes are stopped after the deadline too" stopped "$d"

d="$(root ended)"
STUB_SCOUT_ENDS=1 STUB_RUNNING=1 LOAD_TEST_RUN_DEADLINE_S=60 run "$d" --devices 3
check "a run whose scout ended fails the load test" test "$rc" -eq 1
check "the failure names the run and that scout ended" holds "scout ended before run 1 completed"
check "the failure gives the tail of the log of scout" holds "scout: the stub ends"
check "a run whose scout ended fails before its deadline" \
  test -z "$(grep -F 'did not complete within' <<< "$out")"
check "the processes are stopped after scout ended too" stopped "$d"

d="$(root quits-simulator)"
STUB_SIMULATOR_QUITS=1 STUB_MISSES='^serving ' run "$d" --devices 3
check "a simulator that wrote its line and ended at once counts as started" \
  test "$rc" -eq 0 -a -n "$(grep -E '^    serving 3 devices$' <<< "$out")"
check "a simulator that wrote its line and ended is not named as not started" \
  test -z "$(grep -F 'did not start' <<< "$out")"
check "the stub of grep answered the first read for the simulator's line as empty" \
  test -e "$d.ended.missed"

d="$(root quits-scout)"
STUB_SCOUT_QUITS=1 STUB_MISSES='^listening on ' LOAD_TEST_RUN_DEADLINE_S=1 run "$d" --devices 3
check "a scout that wrote its line and ended at once counts as started" \
  holds "==> scout serves http://127.0.0.1:1/api/v1"
check "a scout that wrote its line and ended is not named as not started" \
  test -z "$(grep -F 'did not start' <<< "$out")"
check "the stub of grep answered the first read for scout's line as empty" \
  test -e "$d.ended.missed"

d="$(root silent-simulator)"
STUB_SIMULATOR_SILENT=1 run "$d" --devices 3
check "a simulator that ended without its line fails the load test at once" test "$rc" -eq 1
check "the failure names the simulator not started" holds "the simulator did not start"

d="$(root unanswered)"
STUB_NO_ANSWER=/runs/run-1 LOAD_TEST_RUN_DEADLINE_S=1 run "$d" --devices 3
check "a run whose API does not answer fails the load test at its deadline" test "$rc" -eq 1
unanswered="the last call that failed: GET /runs/run-1 got no answer within 60 s"
check "the failure names the run and the call that got no answer" \
  holds "run 1 did not complete within 1 s, $unanswered"
check "a call that got no answer is tried again" \
  test "$(grep -c '^GET /runs/run-1 ' <<< "$calls")" -gt 1
check "the processes are stopped after a call without an answer too" stopped "$d"

for list in devices links; do
  d="$(root "unanswered-$list")"
  STUB_NO_ANSWER="/$list?limit=1" run "$d" --devices 3
  check "a list of the $list without an answer fails the load test" test "$rc" -eq 1
  check "the failure names the list of the $list" \
    holds "GET /$list?limit=1 got no answer within 60 s"
  check "no report follows a list of the $list without an answer" \
    test -z "$(grep -F 'Load test:' <<< "$out")"
  check "the processes are stopped after a list of the $list without an answer too" stopped "$d"
done

d="$(root nofiles)"
out="$( (ulimit -n 1000 && env -u CARGO_TARGET_DIR PATH="$stub:$bare" STUB_LOG="$d.log" bash "$SCRIPT" --root "$d" --devices 1000) 2>&1)"; rc=$?
check "a limit of open files below the devices and 64 fails before anything starts" \
  test "$rc" -eq 1 -a ! -s "$d.log"
check "the failure names the limit it needs" holds "need a limit of open files of at least 1064, not 1000"

LOAD_TEST_RUN_DEADLINE_S=soon run "$d" --devices 3
check "a deadline that is no whole number exits 2" test "$rc" -eq 2
LOAD_TEST_RUN_DEADLINE_S=18446744073709551616 run "$d" --devices 3
check "a deadline that would wrap exits 2" test "$rc" -eq 2

for args in "--verbose" "--devices abc" "--devices 0" "--snmp-port 70000" "extra" "--devices"; do
  # shellcheck disable=SC2086 # each case is its words
  run "$d" $args
  check "the argument '$args' exits 2" test "$rc" -eq 2
done

# A value beyond 64 bits would wrap in bash's arithmetic, and a seed beyond them the simulator
# refuses only once it started.
for args in "--devices 18446744073709551617" "--snmp-port 18446744073709551617" \
  "--seed 18446744073709551616" "--seed 100000000000000000000"; do
  # shellcheck disable=SC2086 # each case is its words
  run "$d" $args
  check "the argument '$args' exits 2 before anything starts" test "$rc" -eq 2 -a -z "$calls"
done

# A leading zero reads no value as octal.
d="$(root decimal)"
run "$d" --devices 010
check "--devices 010 passes with ten devices" test "$rc" -eq 0 -a \
  -n "$(grep -F '"ranges":["127.1.0.1-127.1.0.10"]' <<< "$calls")"
run "$d" --devices 09
check "--devices 09 passes with nine devices" test "$rc" -eq 0 -a \
  -n "$(grep -F '"ranges":["127.1.0.1-127.1.0.9"]' <<< "$calls")"
check "--devices 09 reads no value in another base" \
  test -z "$(grep -F 'value too great for base' <<< "$out")"
run "$d" --devices 0000003 --snmp-port 0000016999 --seed 0018446744073709551615
check "leading zeros aside, the values pass and reach the simulator in base 10" \
  test "$rc" -eq 0 -a \
  -n "$(grep -F -- 'serve --devices 3 --first 127.1.0.1 --port 16999 ' <<< "$calls")" -a \
  -n "$(grep -F -- '--seed 18446744073709551615' <<< "$calls")"

summary "Load test self-test"
