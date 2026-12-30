#!/usr/bin/env bash
#
# The load test of Q-5: two identical runs of 'scout serve' over simulated devices, and a report of
# the duration, the devices per second, the prune after each run, the observations stored, and the
# size of the database.
#
# It builds the binaries 'scout' and 'simulator' in release, starts 'simulator serve' with the
# devices on consecutive loopback addresses from 127.1.0.1 on, one port shared by all, and
# 'scout serve' with a configuration and a SQLite database of its own in a work directory. Through
# the REST API it defines the scope 'load' over the devices' range, adds the SNMPv2c community
# 'FAKE_public' to it, and starts a run, waits until the run completes, and then starts a second,
# identical one. The server prunes after a run's status reads completed, then derives each marked
# scope, and logs one line with how long each took; after each run the load test waits for that
# line of the run, and then reads the observations stored by kind, with 'simulator census', and
# the size of the database, its WAL file included.
#
# The report gives per run the duration, the devices per second, the time of the prune and of the
# derivation after it, the targets done and failed, the devices and links the API lists, the
# observations stored, and the size of the database, and then the growth from run 1 to run 2, by
# kind. Run 1's derivation, that of its last wave, lies inside its duration, before its status
# reads completed, so the line "derivation after the prune (ms)" gives the derivation after the
# prune alone. The run of 50,000 devices passes Q-5 where its first run takes at most four hours.
#
# It runs on a human's instruction, not in nuc gate or CI, since one run costs far more than a full
# run of the checks: no table of nuc.toml declares it, which the Latitude of NUC-checks-run-by-nuc
# leaves to a project for a script of its own. scripts/test-load-test.sh runs it on a fixture with
# stubs of cargo, curl, and the two binaries, and a table of nuc.toml declares that self-test.
#
# Bash + coreutils + grep + sed + curl + cargo. Usage:
#     scripts/load-test.sh [--root <dir>] [--devices <n>] [--seed <n>] [--snmp-port <port>]
#         [--work <dir>]
# The root defaults to this repository; the devices to 1000, the seed to 1, the port to 16161.
# The devices lie from 1 to 65000, the port from 1 to 65535, and the seed from 0 to 2^64 - 1, the
# simulator's; a value beyond its range, or no whole number, exits 2 before anything starts.
# Without --work it works in a temporary directory and removes it at the end. The binaries are
# taken from the release directory of CARGO_TARGET_DIR, else of target/ under the root.
# It refuses to start where the limit of open files, ulimit -n, is below the devices and 64, since
# the simulator opens a socket per device. A run that does not complete within five hours, or
# LOAD_TEST_RUN_DEADLINE_S, fails it, and so does a prune after a run that failed, or whose line
# the server has not logged within that time after the run, or a derivation after it that failed,
# in one scope or as a whole. Each call of the API gives up after 60 s, by curl's --max-time: one
# outside the wait for a run fails it then, and one in that wait is tried again until the run's
# deadline, whose failure names the last call that failed. Where 'scout serve' ended during that
# wait, the load test fails at once, with the tail of its log. The duration of a run ends where its
# status reads completed, and so leaves the prune out. LOAD_TEST_ENDPOINTS, from 0 to 255, is
# passed to the simulator as --endpoints, which gives each device that many endpoints and the
# tables that learn and resolve them; where it is not set, the simulator is started without the
# flag, and serves no table.
# Exit code 0 when both runs, the prunes after them, and the derivations after those completed, 1
# when a step failed, 2 on an argument it does not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/load-test.sh [--root <dir>] [--devices <n>] [--seed <n>] [--snmp-port <port>] [--work <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
set -- "${ARGS[@]}"

devices=1000 seed=1 snmp_port=16161 work=""
while (($#)); do
  case "$1" in
    --devices | --seed | --snmp-port | --work)
      (($# >= 2)) || { echo "load-test.sh: '$1' needs a value — usage: $usage" >&2; exit 2; }
      case "$1" in
        --devices) devices="$2" ;;
        --seed) seed="$2" ;;
        --snmp-port) snmp_port="$2" ;;
        --work) work="$2" ;;
      esac
      shift 2
      ;;
    *) break ;;
  esac
done
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "$@"
# Each value is read in base 10 without its leading zeros, and passed on so. Its digits are bounded
# before any arithmetic, so that no number wraps in bash's; the seed, a number of 64 bits for the
# simulator, is compared as text, since bash's arithmetic holds only 63.
for name in devices seed snmp_port; do
  [[ "${!name}" =~ ^0*([0-9]+)$ ]] || {
    echo "load-test.sh: '${!name}' is no whole number — usage: $usage" >&2
    exit 2
  }
  printf -v "$name" '%s' "${BASH_REMATCH[1]}"
done
if ((${#devices} > 5)) || ((devices < 1 || devices > 65000)); then
  echo "load-test.sh: --devices must lie from 1 to 65000" >&2
  exit 2
fi
if ((${#snmp_port} > 5)) || ((snmp_port < 1 || snmp_port > 65535)); then
  echo "load-test.sh: --snmp-port must be a port" >&2
  exit 2
fi
seed_max=18446744073709551615
# shellcheck disable=SC2071 # text, not arithmetic: of equal length, the digits compare as numbers
if ((${#seed} > ${#seed_max})) || [[ ${#seed} -eq ${#seed_max} && "$seed" > "$seed_max" ]]; then
  echo "load-test.sh: --seed must lie from 0 to $seed_max" >&2
  exit 2
fi
# The simulator opens a socket per device, beside a few files of its own; scout counts its files
# against a limit of its own.
limit="$(ulimit -n)"
[[ "$limit" == unlimited ]] || ((limit >= devices + 64)) || {
  echo "load-test.sh: $devices devices need a limit of open files of at least $((devices + 64)), not $limit (ulimit -n)" >&2
  exit 1
}

# The v2c community of the simulated devices, an obvious fake.
fake_v2c="FAKE_public"
# A run that takes longer than five hours fails Q-5 anyway; the load test gives up on it then.
deadline_s="${LOAD_TEST_RUN_DEADLINE_S:-18000}"
# At most nine digits, so that no number wraps in bash's arithmetic.
if ! [[ "$deadline_s" =~ ^0*[0-9]{1,9}$ ]]; then
  echo "load-test.sh: LOAD_TEST_RUN_DEADLINE_S '$deadline_s' is no whole number below 10^9" >&2
  exit 2
fi
RUN_DEADLINE_MS=$((10#$deadline_s * 1000))
endpoints=() each=""
if [[ -n "${LOAD_TEST_ENDPOINTS+set}" ]]; then
  k="$LOAD_TEST_ENDPOINTS"
  if ! [[ "$k" =~ ^0*[0-9]{1,3}$ ]] || ((10#$k > 255)); then
    echo "load-test.sh: LOAD_TEST_ENDPOINTS '$k' must lie from 0 to 255" >&2
    exit 2
  fi
  endpoints=(--endpoints "$((10#$k))")
  each=", $((10#$k)) endpoints each"
fi
FIRST="127.1.0.1"

# last_address <first> <count> — the address <count>-1 places after <first>.
last_address() {
  local a b c d n
  IFS=. read -r a b c d <<<"$1"
  n=$(((a << 24) + (b << 16) + (c << 8) + d + $2 - 1))
  echo "$((n >> 24 & 255)).$((n >> 16 & 255)).$((n >> 8 & 255)).$((n & 255))"
}

# now_ms — the time in milliseconds.
now_ms() { echo "$(($(date +%s%N) / 1000000))"; }

fail() { echo "load-test.sh: $*" >&2; exit 1; }

if [[ -z "$work" ]]; then
  work="$(mktemp -d)" || fail "no temporary directory"
  remove_work=1
else
  mkdir -p "$work" || fail "'$work' does not make a directory"
  work="$(cd "$work" && pwd)"
  remove_work=0
fi
pids=()
cleanup() {
  local pid
  for pid in "${pids[@]}"; do kill "$pid" 2>/dev/null; done
  for pid in "${pids[@]}"; do wait "$pid" 2>/dev/null; done
  ((remove_work)) && rm -rf "$work"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

echo "==> building scout and simulator in release"
cargo build --release --quiet -p app -p simulator || fail "the build failed"
bin="${CARGO_TARGET_DIR:-$ROOT/target}/release"
[[ "$bin" == /* ]] || bin="$ROOT/$bin"

# wait_line <file> <pid> <pattern> <seconds> — the first line of the file that matches, once the
# process wrote it; fails when the process ended without it or the time ran out first.
wait_line() {
  local file="$1" pid="$2" pattern="$3" deadline=$(($(date +%s) + $4)) line
  while (($(date +%s) <= deadline)); do
    line="$(grep -m1 -e "$pattern" "$file" 2>/dev/null)"
    [[ -n "$line" ]] && { echo "$line"; return 0; }
    if ! kill -0 "$pid" 2>/dev/null; then
      # The process may have written the line and ended after the read: the log is read once more.
      grep -m1 -e "$pattern" "$file" 2>/dev/null && return 0
      return 1
    fi
    sleep 0.2
  done
  return 1
}

last="$(last_address "$FIRST" "$devices")"
echo "==> starting $devices simulated devices, $FIRST-$last, port $snmp_port, seed $seed$each"
"$bin/simulator" serve --devices "$devices" --first "$FIRST" --port "$snmp_port" \
  --community "$fake_v2c" --seed "$seed" "${endpoints[@]}" >"$work/simulator.log" 2>&1 &
pids+=($!)
serving="$(wait_line "$work/simulator.log" "${pids[-1]}" '^serving ' 600)" ||
  fail "the simulator did not start: $(cat "$work/simulator.log")"
echo "    $serving"

db="$work/scout.db"
"$bin/scout" key create "$work/scout.key" >/dev/null || fail "the key was not created"
token="$("$bin/scout" token create administer load --database "$db")" || fail "no token"
mkdir -p "$work/state"
cat >"$work/scout.conf" <<EOF
database = $db
key = $work/scout.key
listen = 127.0.0.1:0
state = $work/state
snmp_port = $snmp_port
EOF
"$bin/scout" serve --config "$work/scout.conf" >"$work/scout.log" 2>&1 &
pids+=($!)
scout_pid=$!
listening="$(wait_line "$work/scout.log" "$scout_pid" '^listening on ' 60)" ||
  fail "scout did not start: $(cat "$work/scout.log")"
api="http://${listening#listening on }/api/v1"
echo "==> scout serves $api"

# The seconds a call of the API may take before curl gives up on it.
CALL_LIMIT_S=60

# call <method> <path> [body] — the body of the API's answer; fails on a status of 300 or more,
# and on an answer that does not come within CALL_LIMIT_S.
call() {
  local args=(-sS -X "$1" -H "Authorization: Bearer $token" -w '\n%{http_code}'
    --max-time "$CALL_LIMIT_S")
  [[ -n "${3:-}" ]] && args+=(-H 'Content-Type: application/json' --data-binary "$3")
  local out code
  out="$(curl "${args[@]}" "$api$2")"
  case $? in
    0) ;;
    28) fail "$1 $2 got no answer within $CALL_LIMIT_S s" ;;
    *) fail "$1 $2 did not reach the API" ;;
  esac
  code="${out##*$'\n'}"
  ((code < 300)) || fail "$1 $2 answered $code: ${out%$'\n'*}"
  printf '%s\n' "${out%$'\n'*}"
}

# field <json> <name> — the value of a string or number field of the JSON text.
field() { sed -n "s/.*\"$2\":\"\{0,1\}\([^\",}]*\).*/\1/p" <<<"$1" | head -n1; }

# count_list <json> <name> — the entries of a list of strings of the JSON text.
count_list() {
  local list
  list="$(sed -n "s/.*\"$2\":\[\([^]]*\)\].*/\1/p" <<<"$1")"
  [[ -z "$list" ]] && { echo 0; return; }
  echo $(($(tr -cd ',' <<<"$list" | wc -c) + 1))
}

call PUT /scopes/load "{\"ranges\":[\"$FIRST-$last\"]}" >/dev/null
call POST /credentials "{\"name\":\"load-v2c\",\"scope\":\"load\",\"community\":\"$fake_v2c\"}" >/dev/null

# size_of <path> — the bytes of the database file and its WAL file.
size_of() {
  local total=0 f
  for f in "$1" "$1-wal"; do
    [[ -f "$f" ]] && total=$((total + $(stat -c %s "$f")))
  done
  echo "$total"
}

# run <n> — starts a run, waits for it and the prune after it, and keeps its numbers as run<n>_*.
run() {
  local n="$1" started body id status ended pruned ms failed device_page link_page last=""
  echo "==> run $n"
  started="$(now_ms)"
  body="$(call POST /runs '{"scope":"load"}')"
  id="$(field "$body" id)"
  [[ -n "$id" ]] || fail "the run did not start: $body"
  # A call that failed is tried again while scout runs. Where the deadline fires, it names the
  # last that failed by the last line of its error, the one of fail, which follows the one curl
  # prints.
  while :; do
    if ! status="$(call GET "/runs/$id" 2>&1)"; then
      echo "$status" >&2
      status="${status##*$'\n'}"
      last=", the last call that failed: ${status#load-test.sh: }" status=""
    fi
    [[ "$(field "$status" state)" == completed ]] && break
    kill -0 "$scout_pid" 2>/dev/null ||
      fail "scout ended before run $n completed: $(tail -n 5 "$work/scout.log")"
    (($(now_ms) - started < RUN_DEADLINE_MS)) ||
      fail "run $n did not complete within $((RUN_DEADLINE_MS / 1000)) s$last"
    sleep 0.5
  done
  ended="$(now_ms)"
  printf -v "run${n}_ms" '%s' $((ended - started))
  # The line the server logs once the prune after the run and the derivation after it completed,
  # or the one of a prune that failed.
  pruned="$(wait_line "$work/scout.log" "$scout_pid" \
    "^scout: the prune after the run $id \(took\|failed\)" "$((RUN_DEADLINE_MS / 1000))")" ||
    fail "no prune after run $n was logged: $(tail -n 5 "$work/scout.log")"
  ms='([0-9]+\.[0-9]{3}) ms'
  [[ "$pruned" =~ took\ $ms,\ the\ derivation\ after\ it\ $ms$ ]] ||
    fail "the prune after run $n: ${pruned#scout: }"
  printf -v "run${n}_prune_ms" '%s' "${BASH_REMATCH[1]}"
  printf -v "run${n}_derive_ms" '%s' "${BASH_REMATCH[2]}"
  # The server logs a derivation that failed, in one scope or as a whole, before that line.
  failed="^scout: the derivation \(of the scope .* \)\?after the prune after the run $id failed"
  failed="$(grep -m1 -e "$failed" "$work/scout.log")" &&
    fail "the derivation after run $n: ${failed#scout: }"
  printf -v "run${n}_done" '%s' "$(count_list "$status" "done")"
  printf -v "run${n}_failed" '%s' "$(grep -o '"target":' <<<"$status" | wc -l)"
  # A call in a command substitution fails only its subshell, so its failure ends the load test
  # here.
  device_page="$(call GET '/devices?limit=1')" || exit 1
  link_page="$(call GET '/links?limit=1')" || exit 1
  printf -v "run${n}_devices" '%s' "$(field "$device_page" total)"
  printf -v "run${n}_links" '%s' "$(field "$link_page" total)"
  "$bin/simulator" census --database "$db" >"$work/census-$n.txt" || fail "the census failed"
  printf -v "run${n}_observations" '%s' "$(sed -n 's/^\([0-9]*\) total$/\1/p' "$work/census-$n.txt")"
  printf -v "run${n}_bytes" '%s' "$(size_of "$db")"
}

run 1
run 2

# rate <devices> <ms> — devices per second, to two places.
rate() { local r=$(($1 * 100000 / ($2 > 0 ? $2 : 1))); printf '%d.%02d' $((r / 100)) $((r % 100)); }

# seconds <ms> — the milliseconds as seconds, to one place.
seconds() { printf '%d.%d' $(($1 / 1000)) $(($1 % 1000 / 100)); }

# row <label> <run 1> <run 2> — a row of the report's table, its label as wide as the widest.
row() { printf '%-31s %16s %16s\n' "$@"; }

# shellcheck disable=SC2154 # run1_* and run2_* are set by run through printf -v
{
  echo
  echo "Load test: $devices devices, seed $seed$each"
  row "" "run 1" "run 2"
  row "duration (s)" "$(seconds "$run1_ms")" "$(seconds "$run2_ms")"
  row "devices per second" "$(rate "$devices" "$run1_ms")" "$(rate "$devices" "$run2_ms")"
  row "prune after (ms)" "$run1_prune_ms" "$run2_prune_ms"
  row "derivation after the prune (ms)" "$run1_derive_ms" "$run2_derive_ms"
  row "targets done" "$run1_done" "$run2_done"
  row "targets failed" "$run1_failed" "$run2_failed"
  row "devices listed" "$run1_devices" "$run2_devices"
  row "links listed" "$run1_links" "$run2_links"
  row "observations stored" "$run1_observations" "$run2_observations"
  row "database (bytes)" "$run1_bytes" "$run2_bytes"
  echo
  echo "Growth from run 1 to run 2: $((run2_observations - run1_observations)) observations, $((run2_bytes - run1_bytes)) bytes"
  join -a2 -1 2 -2 2 -e 0 -o 0,1.1,2.1 \
    <(sed '/ total$/d' "$work/census-1.txt" | sort -k2) \
    <(sed '/ total$/d' "$work/census-2.txt" | sort -k2) |
    while read -r kind one two; do
      printf '  %-28s %+d\n' "$kind" $((two - one))
    done
  echo
  # A run whose time per device grows with the devices stored takes the second line, not the first.
  echo "Run 1 extrapolated to 50000 devices, linear: $(seconds $((run1_ms * 50000 / devices))) s"
  echo "Run 1 extrapolated to 50000 devices, quadratic: $(seconds $((run1_ms * 50000 * 50000 / devices / devices))) s"
}
