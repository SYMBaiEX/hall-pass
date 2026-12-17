#!/bin/sh
# Local development stack. Run the Mac app separately so it never inherits gateway credentials.
set -eu
umask 077
cd "$(dirname "$0")/.."
private="$PWD/.build/cloud/private"
mkdir -p "$private"
case "${1-}" in
  --test-idp) export HP_LOCAL_DATABASE="hall-pass-test-$(date +%s)-$$" ;;
  "") unset HP_LOCAL_DATABASE ;;
  *) echo "Usage: sh scripts/cloud-local.sh [--test-idp]" >&2; exit 2 ;;
esac

db_pid=
runner_pid=
web_pid=
cleanup() {
  for pid in "$web_pid" "$runner_pid" "$db_pid"; do
    if [ -n "$pid" ]; then kill "$pid" 2>/dev/null || true; fi
  done
}
trap cleanup EXIT
trap 'exit 130' INT TERM
wait_for() {
  for _ in $(seq 1 "${3:-100}"); do
    if curl --silent --fail --max-time 1 "$1" >/dev/null; then return; fi
    kill -0 "$2" 2>/dev/null || break
    sleep .2
  done
  echo "Could not start $1" >&2
  exit 1
}

if [ ! -d website/node_modules/jose ]; then npm --prefix website ci; fi
sh website/sync.sh
python3 website/server/bundle.py
if ! curl -sf --max-time 1 http://127.0.0.1:3700/v1/ping >/dev/null; then
  sh scripts/spacetime-local.sh start >.build/cloud/stdb.log 2>&1 &
  db_pid=$!
  wait_for http://127.0.0.1:3700/v1/ping "$db_pid"
fi
sh scripts/spacetime-local.sh publish
export HP_RUNNER_URL=http://127.0.0.1:7420 HP_RUNNER_PORT=7420
if [ ! -e "$private/runner" ]; then openssl rand -hex 32 > "$private/runner"; fi
HP_RUNNER_TOKEN=$(cat "$private/runner")
export HP_RUNNER_TOKEN
if ! curl -sf --max-time 1 "$HP_RUNNER_URL/healthz" >/dev/null; then
  (
    unset HP_DB_TOKEN HP_AUTH_CLIENT_ID
    if [ "$(uname)" = Darwin ] && [ -z "${DOCKER_HOST:-}" ] && [ "${HP_RUNNER_RUNTIME:-docker}" = docker ]; then
      # Explicitly use the dedicated VM profile. Do not change the global Docker context.
      colima status -p hall-pass >/dev/null 2>&1 || colima start hall-pass --cpu 3 --memory 3 --disk 28 --mount none --activate=false
      colima ssh-config -p hall-pass > "$private/ssh.config"
      unset DOCKER_CONTEXT
      export DOCKER_HOST="unix://$private/docker.sock"
      if ! docker info >/dev/null 2>&1; then
        if [ -S "$private/docker.sock" ]; then rm "$private/docker.sock"; fi
        ssh -F "$private/ssh.config" -o ExitOnForwardFailure=yes -fNL "$private/docker.sock:/run/user/$(id -u)/docker.sock" colima-hall-pass
      fi
    fi
    if [ ! -f services/runner/provisioned.lock.json ]; then node services/runner/provision.mjs; fi
    exec node services/runner/server.js
  ) &
  runner_pid=$!
  wait_for "$HP_RUNNER_URL/healthz" "$runner_pid" 4500
fi
node --input-type=module -e '
const ready = await fetch(process.env.HP_RUNNER_URL+"/readyz",{headers:{authorization:"Bearer "+process.env.HP_RUNNER_TOKEN}})
if(!ready.ok) throw Error("Runner unavailable. Check the rootless runtime and provisioned image digests.")'
sh scripts/spacetime-local.sh dev "$@" &
web_pid=$!
wait "$web_pid"
