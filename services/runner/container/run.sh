#!/bin/sh
# Runs inside the disposable container only. Input is a length-framed payload.
set -u
umask 077

fail() {
  echo "invalid runner input" >&2
  exit 90
}

IFS= read -r magic || fail
[ "$magic" = "HP_RUNNER_V1" ] || fail

read_field() {
  case $1 in
    ''|*[!0-9]*) fail ;;
  esac
  [ "$1" -le "$2" ] || fail
  field=''
  lines=$((($1 + 75) / 76))
  i=0
  while [ "$i" -lt "$lines" ]; do
    IFS= read -r line || fail
    field=$field$line
    i=$((i + 1))
  done
  [ "${#field}" -eq "$1" ] || fail
}

IFS= read -r source_count || fail
read_field "$source_count" 87384
source64=$field
IFS= read -r stdin_count || fail
read_field "$stdin_count" 21848
stdin64=$field
if IFS= read -r extra; then
  fail
fi

case "${1-}" in
  python|javascript|typescript|rust|go|cpp|c) language=$1 ;;
  *) fail ;;
esac

case_dir=/work/case
mkdir -p "$case_dir" || fail
chmod 700 "$case_dir" 2>/dev/null || true
cd "$case_dir" || fail

printf '%s' "$source64" | base64 -d > source.raw 2>/dev/null || fail
printf '%s' "$stdin64" | base64 -d > stdin 2>/dev/null || fail

case "$language" in
  python)
    cp source.raw main.py || fail
    python3 main.py < stdin
    ;;
  javascript)
    cp source.raw main.js || fail
    node --no-warnings main.js < stdin
    ;;
  typescript)
    cp source.raw main.ts || fail
    node --no-warnings --experimental-transform-types main.ts < stdin
    ;;
  rust)
    cp source.raw main.rs || fail
    rustc --edition=2021 -C opt-level=0 -C debuginfo=0 -o main main.rs && ./main < stdin
    ;;
  go)
    cp source.raw main.go || fail
    GO111MODULE=off go build -o main main.go && ./main < stdin
    ;;
  c)
    cp source.raw main.c || fail
    cc -std=c11 -O1 -Wall -Wextra -o main main.c && ./main < stdin
    ;;
  cpp)
    cp source.raw main.cpp || fail
    c++ -std=c++17 -O1 -Wall -Wextra -o main main.cpp && ./main < stdin
    ;;
esac
