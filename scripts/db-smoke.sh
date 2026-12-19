#!/usr/bin/env bash
# Runs the guard's core against one database and checks what it wrote there: migrations, modes, the journal, the
# events, a restart in ARMED, and the alarm triggers. CI runs it on SQLite, PostgreSQL, and MySQL, and so can you:
#
#   scripts/db-smoke.sh <binary> <query command>
#
# DATABASE_URL (and DATABASE_PASSWORD) pick the database, which must be empty. The query command reads SQL on stdin
# and prints rows as tab-separated text. The script sets SMOKE_DATA to its data folder, so for SQLite it is
# 'sqlite3 -tabs "$SMOKE_DATA/sentinela.db"', for PostgreSQL 'psql -tA -F "$(printf "\t")" "$PSQL_URL"', for MySQL
# 'mysql -N -B -h 127.0.0.1 -u sentinela sentinela'.
set -euo pipefail

bin=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
query=$2
port=${SMOKE_PORT:-18090}
work=$(mktemp -d)
export SMOKE_DATA=$work/data
pid=
trap '[ -n "$pid" ] && kill "$pid" 2>/dev/null; rm -rf "$work"' EXIT

fail() {
  echo "✗ $*" >&2
  echo "--- log" >&2
  cat "$work/log" >&2
  exit 1
}

start() {
  (cd "$work" && SENTINELA_PORT=$port SENTINELA__METRICS__PORT=0 SENTINELA__STORAGE__DATA_DIR="$work/data" \
    SENTINELA__ARMING__EXIT_DELAY_SECONDS=1 RUST_LOG=info exec "$bin" >>"$work/log" 2>&1) &
  pid=$!
  for _ in $(seq 100); do
    curl -fs "localhost:$port/health" >/dev/null && return
    kill -0 "$pid" 2>/dev/null || fail "the service exited at start"
    sleep 0.1
  done
  fail "no /health in 10 s"
}

stop() {
  kill -TERM "$pid"
  wait "$pid" || fail "the stop exited with $?"
  pid=
}

mode() { curl -fs "localhost:$port/local/mode" | sed -E 's/.*"mode":"([A-Z_]+)".*/\1/'; }

expect_mode() {
  local got
  got=$(mode)
  [ "$got" = "$1" ] || fail "mode $got, expected $1 ($2)"
  echo "✓ $1: $2"
}

event() {
  curl -fs -X POST -H 'content-type: application/json' -d "{\"kind\":\"$1\",\"camera\":\"cam\",\"zone\":\"$2\"}" \
    "localhost:$port/local/events" >/dev/null
  sleep 0.3
}

start
grep -q 'Database ready.*applied=[1-9]' "$work/log" || fail "the first start applied no migrations"
expect_mode DISARMED "a new database"
curl -fs -X POST "localhost:$port/local/arm" >/dev/null
expect_mode ARMING "arm starts the exit delay"
sleep 1.5
expect_mode ARMED "the exit delay ends"
event motion garden
expect_mode ARMED "motion alone"
event person garden
expect_mode ALARM "a person outside the entry zone"
curl -fs -X POST "localhost:$port/local/disarm" >/dev/null
expect_mode DISARMED "disarm ends the alarm"
curl -fs -X POST "localhost:$port/local/arm" >/dev/null
sleep 1.5
expect_mode ARMED "armed again"
stop
start
expect_mode ARMED "the restart keeps the guard"
grep -q 'Database ready.*applied=0' "$work/log" || fail "the second start applied migrations again"
grep -q 'Streams start' "$work/log" || fail "the restart in ARMED started no streams"
triggers() { curl -fs "localhost:$port/local/triggers"; }
put_triggers() { curl -fs -X PUT -H 'content-type: application/json' -d "{\"triggers\":$1}" "localhost:$port/local/triggers" >/dev/null; }
[ "$(triggers)" = '{"triggers":["person","contact"],"source":"config"}' ] || fail "the triggers aren't the config's: $(triggers)"
put_triggers '["motion","person"]'
event motion garden
expect_mode ALARM "motion once it's a trigger"
curl -fs -X POST "localhost:$port/local/disarm" >/dev/null
stop
start
[ "$(triggers)" = '{"triggers":["motion","person"],"source":"saved"}' ] || fail "the chosen triggers didn't survive the restart: $(triggers)"
echo "✓ the chosen triggers survive a restart"
put_triggers null
[ "$(triggers)" = '{"triggers":["person","contact"],"source":"config"}' ] || fail "null doesn't bring the config's triggers back"
echo "✓ null brings the config's triggers back"
stop

# The clients print NULL as empty text, NULL, or \N: drop it.
rows() { echo "$1" | bash -c "$query" | tr '\t' ' ' | sed -E 's/(NULL|\\N)//g; s/ +/ /g; s/ +$//'; }
journal=$(rows "SELECT action, from_mode, to_mode FROM audit ORDER BY id")
expected="start DISARMED
arm DISARMED ARMING
exit-delay-over ARMING ARMED
intrusion ARMED ALARM
disarm ALARM DISARMED
arm DISARMED ARMING
exit-delay-over ARMING ARMED
stop ARMED
start ARMED
triggers
intrusion ARMED ALARM
disarm ALARM DISARMED
stop DISARMED
start DISARMED
triggers
stop DISARMED"
[ "$journal" = "$expected" ] || fail "the journal differs:
$journal"
echo "✓ the journal has every change with its modes"
events=$(rows "SELECT kind, zone FROM events ORDER BY id")
[ "$events" = "motion garden
person garden
motion garden" ] || fail "the events differ: $events"
echo "✓ the events kept while guarded"
echo "✓ all good on $(echo "${DATABASE_URL:-sqlite}" | cut -d: -f1)"
