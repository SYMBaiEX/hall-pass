#!/bin/sh
# Provision and drive the local SpacetimeDB development host.
set -eu
umask 077

cd "$(dirname "$0")/.."

VERSION=2.18.0
CLOUD_DIR=.build/cloud
BIN_DIR=$CLOUD_DIR/bin
DATA_DIR=$CLOUD_DIR/data
PRIVATE_DIR=$CLOUD_DIR/private
ARCHIVE=$CLOUD_DIR/server.tgz
CLI=$BIN_DIR/spacetimedb-cli
STANDALONE=$BIN_DIR/spacetimedb-standalone
OWNER_FILE=$PRIVATE_DIR/owner.json
MODULE_DIR=services/spacetime
HP_DB_URL=http://127.0.0.1:3700
HP_DB_NAME=${HP_LOCAL_DATABASE:-hall-pass-dev2}
case "$HP_DB_NAME" in
  *[!a-z0-9-]*) echo "Invalid local database name" >&2; exit 2 ;;
  hall-pass-dev2|hall-pass-test-?*) ;;
  *) echo "Use hall-pass-dev2 or hall-pass-test-<name>" >&2; exit 2 ;;
esac

usage() {
  cat >&2 <<'EOF'
Usage: sh scripts/spacetime-local.sh <command> [args]

Commands:
  install       Download, verify, and install pinned SpacetimeDB v2.18.0 binaries
  start         Run the local database in the foreground on 127.0.0.1:3700
  publish       Build services/spacetime and publish to the local development database
  test          Run database contract tests against the running local development database
  dev [args]    Run scripts/cloud-dev.mjs with local database credentials;
                forwards args such as --test-idp
EOF
}

die() {
  echo "spacetime-local: $*" >&2
  exit 1
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || die "missing required command: $1"
}

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  elif command -v openssl >/dev/null 2>&1; then
    openssl dgst -sha256 "$1" | awk '{print $NF}'
  else
    return 1
  fi
}

asset_for_platform() {
  case "$(uname -s):$(uname -m)" in
    Darwin:arm64)
      ASSET=spacetime-aarch64-apple-darwin.tar.gz
      ASSET_SHA256=16c112050129c2d71d48529d9a27403a1461f6a797708033936a6acd4b596610
      ;;
    Linux:x86_64)
      ASSET=spacetime-x86_64-unknown-linux-gnu.tar.gz
      ASSET_SHA256=e793d1e01012c16d44bc71f0245afc95bb6a1f7812a8994284cbe2cd1ac821e5
      ;;
    *)
      die "unsupported platform; only darwin/arm64 and linux/x86_64 are provisioned"
      ;;
  esac
}

verify_archive() {
  actual=$(sha256_file "$ARCHIVE") || die "no SHA-256 checksum tool found"
  [ "$actual" = "$ASSET_SHA256" ]
}

download_archive() {
  need_cmd curl
  tmp=$CLOUD_DIR/.server.download.$$
  trap 'rm -f "$tmp"' 0 1 2 15
  url="https://github.com/clockworklabs/SpacetimeDB/releases/download/v$VERSION/$ASSET"
  echo "Downloading SpacetimeDB v$VERSION ($ASSET)"
  if ! curl -fsSL --retry 3 --retry-delay 1 --connect-timeout 20 -o "$tmp" "$url"; then
    rm -f "$tmp"
    die "download failed"
  fi
  downloaded=$(sha256_file "$tmp") || die "no SHA-256 checksum tool found"
  if [ "$downloaded" != "$ASSET_SHA256" ]; then
    rm -f "$tmp"
    die "downloaded archive checksum mismatch"
  fi
  mv "$tmp" "$ARCHIVE"
  trap - 0 1 2 15
}

install_file() {
  src=$1
  dest=$2
  tmp="$dest.tmp.$$"
  cp "$src" "$tmp" || die "could not copy $(basename "$dest")"
  chmod 755 "$tmp"
  mv -f "$tmp" "$dest"
}

install_binaries() {
  asset_for_platform
  need_cmd tar
  need_cmd awk
  mkdir -p "$BIN_DIR"

  if [ -f "$ARCHIVE" ]; then
    verify_archive || die "cached release archive checksum mismatch: $ARCHIVE"
  else
    download_archive
  fi

  need_cmd find
  need_cmd sed
  extract_tmp=$(mktemp -d "$CLOUD_DIR/.install.XXXXXX") || die "could not create temporary directory"
  trap 'rm -rf "$extract_tmp"' 0 1 2 15
  if ! tar -xzf "$ARCHIVE" -C "$extract_tmp"; then
    rm -rf "$extract_tmp"
    trap - 0 1 2 15
    die "could not extract verified release archive"
  fi

  cli_src=$extract_tmp/spacetimedb-cli
  standalone_src=$extract_tmp/spacetimedb-standalone
  if [ ! -f "$cli_src" ]; then
    cli_src=$(find "$extract_tmp" -type f -name spacetimedb-cli -print 2>/dev/null | sed -n '1p')
  fi
  if [ ! -f "$standalone_src" ]; then
    standalone_src=$(find "$extract_tmp" -type f -name spacetimedb-standalone -print 2>/dev/null | sed -n '1p')
  fi
  [ -n "$cli_src" ] && [ -f "$cli_src" ] || die "release archive does not contain spacetimedb-cli"
  [ -n "$standalone_src" ] && [ -f "$standalone_src" ] || die "release archive does not contain spacetimedb-standalone"

  install_file "$cli_src" "$CLI"
  install_file "$standalone_src" "$STANDALONE"
  rm -rf "$extract_tmp"
  trap - 0 1 2 15
  echo "Installed verified SpacetimeDB v$VERSION binaries."
}

binary_matches_pin() {
  command -v awk >/dev/null 2>&1 || return 1
  "$1" --version 2>/dev/null | awk -v wanted="$VERSION" '{ for (i = 1; i <= NF; i++) if ($i == wanted || $i == wanted ";") found = 1 } END { exit !found }'
}

ensure_binaries() {
  if [ ! -x "$CLI" ] || [ ! -x "$STANDALONE" ] || ! binary_matches_pin "$CLI" || ! binary_matches_pin "$STANDALONE"; then
    install_binaries
  fi
}

ensure_layout() {
  mkdir -p "$PRIVATE_DIR"
  if [ ! -e "$PRIVATE_DIR/key.pem" ] && [ ! -e "$PRIVATE_DIR/pub.pem" ] && [ ! -e "$OWNER_FILE" ] && [ ! -e "$DATA_DIR" ]; then
    openssl ecparam -genkey -name prime256v1 -noout -out "$PRIVATE_DIR/key.pem"
    openssl ec -in "$PRIVATE_DIR/key.pem" -pubout -out "$PRIVATE_DIR/pub.pem"
  fi
  [ -s "$PRIVATE_DIR/key.pem" ] || die "missing $PRIVATE_DIR/key.pem"
  [ -s "$PRIVATE_DIR/pub.pem" ] || die "missing $PRIVATE_DIR/pub.pem"
  mkdir -p "$DATA_DIR"
}

json_field() {
  node -e '
const fs = require("fs");
const file = process.argv[1];
const field = process.argv[2];
let doc;
try {
  doc = JSON.parse(fs.readFileSync(file, "utf8"));
} catch {
  process.exit(1);
}
const value = doc && doc[field];
if (typeof value !== "string" || value.length === 0) process.exit(1);
process.stdout.write(value);
' "$1" "$2"
}

owner_token() {
  json_field "$OWNER_FILE" token
}

create_owner() {
  need_cmd curl
  need_cmd node
  tmp=$PRIVATE_DIR/.owner.json.$$
  trap 'rm -f "$tmp"' 0 1 2 15
  if ! curl -fsS -X POST -H 'accept: application/json' -o "$tmp" "$HP_DB_URL/v1/identity"; then
    rm -f "$tmp"
    die "could not create an identity; is the local database running?"
  fi
  chmod 600 "$tmp" 2>/dev/null || true
  if ! json_field "$tmp" identity >/dev/null || ! json_field "$tmp" token >/dev/null; then
    rm -f "$tmp"
    die "local database returned an invalid identity response"
  fi
  mv "$tmp" "$OWNER_FILE"
  trap - 0 1 2 15
  echo "Created local SpacetimeDB owner identity."
}

ensure_owner() {
  if [ ! -f "$OWNER_FILE" ]; then
    create_owner
  fi
  if ! json_field "$OWNER_FILE" identity >/dev/null || ! owner_token >/dev/null; then
    die "invalid $OWNER_FILE; refusing to replace an existing owner identity"
  fi
}

verify_owner() {
  identity=$(json_field "$OWNER_FILE" identity) || die "could not read owner identity"
  token=$(owner_token) || die "could not read owner token"
  need_cmd curl
  if ! printf 'Authorization: Bearer %s\n' "$token" | curl -fsS -o /dev/null -H @- "$HP_DB_URL/v1/identity/$identity/verify"; then
    die "owner identity verification failed; refusing to continue"
  fi
}

source_cargo() {
  if [ -f "$HOME/.cargo/env" ]; then
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env"
  fi
  need_cmd cargo
}

cargo_metadata_summary() {
  node -e '
let input = "";
process.stdin.on("data", (chunk) => { input += chunk; });
process.stdin.on("end", () => {
  let doc;
  try {
    doc = JSON.parse(input);
  } catch {
    process.exit(1);
  }
  const packages = doc.packages || [];
  const pkg = packages.find((p) => String(p.manifest_path || "").endsWith("/services/spacetime/Cargo.toml")) || packages[0];
  if (!doc.target_directory || !pkg) process.exit(1);
  const targets = pkg.targets || [];
  const target = targets.find((t) => (t.kind || []).includes("cdylib")) ||
    targets.find((t) => (t.crate_types || []).includes("cdylib")) ||
    targets.find((t) => (t.kind || []).includes("lib")) ||
    targets[0];
  if (!target || !target.name) process.exit(1);
  process.stdout.write(doc.target_directory + "\n" + target.name.replace(/-/g, "_") + "\n");
});
'
}

build_module() {
  [ -d "$MODULE_DIR" ] || die "missing $MODULE_DIR"
  [ -f "$MODULE_DIR/Cargo.toml" ] || die "missing $MODULE_DIR/Cargo.toml"
  source_cargo
  need_cmd node

  echo "Building services/spacetime for wasm32-unknown-unknown"
  set --
  if [ "${HP_TEST_MIGRATION:-}" = 1 ]; then
    case "$HP_DB_NAME" in
      hall-pass-test-*) set -- --features prelaunch-migration ;;
      *) die "migration rehearsal requires an isolated test database" ;;
    esac
  fi
  cargo build "$@" --locked --release --target wasm32-unknown-unknown --manifest-path "$MODULE_DIR/Cargo.toml" || die "module build failed"

  if ! metadata=$(cargo metadata --no-deps --format-version 1 --manifest-path "$MODULE_DIR/Cargo.toml"); then
    die "could not read cargo metadata"
  fi
  if ! summary=$(printf '%s' "$metadata" | cargo_metadata_summary); then
    die "could not determine module wasm artifact"
  fi
  target_dir=$(printf '%s\n' "$summary" | sed -n '1p')
  target_name=$(printf '%s\n' "$summary" | sed -n '2p')
  wasm_dir=$target_dir/wasm32-unknown-unknown/release

  WASM_FILE=
  if [ -n "$target_name" ] && [ -f "$wasm_dir/$target_name.wasm" ]; then
    WASM_FILE=$wasm_dir/$target_name.wasm
  else
    count=0
    found=
    for wasm in "$wasm_dir"/*.wasm; do
      [ -f "$wasm" ] || continue
      count=$((count + 1))
      found=$wasm
    done
    if [ "$count" -eq 1 ]; then
      WASM_FILE=$found
    elif [ "$count" -gt 1 ]; then
      die "multiple wasm artifacts found; refusing to guess"
    fi
  fi
  [ -n "$WASM_FILE" ] && [ -s "$WASM_FILE" ] || die "module wasm artifact not found"
}

publish_module() {
  ensure_binaries
  ensure_owner
  verify_owner
  build_module
  need_cmd curl

  token=$(owner_token) || die "could not read owner token"
  response_tmp=$(mktemp "$CLOUD_DIR/.publish.XXXXXX") || die "could not create temporary file"
  trap 'rm -f "$response_tmp"' 0 1 2 15
  if ! printf 'Authorization: Bearer %s\n' "$token" | curl -fsS -X PUT \
    -H @- \
    -H 'content-type: application/wasm' \
    --data-binary "@$WASM_FILE" \
    -o "$response_tmp" \
    "$HP_DB_URL/v1/database/$HP_DB_NAME"; then
    rm -f "$response_tmp"
    trap - 0 1 2 15
    die "publish failed"
  fi

  if ! summary=$(node -e '
const fs = require("fs");
let doc;
try {
  doc = JSON.parse(fs.readFileSync(process.argv[1], "utf8"));
} catch {
  process.exit(1);
}
const success = doc && doc.Success;
if (!success || typeof success.database_identity !== "string" || typeof success.op !== "string") process.exit(1);
process.stdout.write("Published " + process.argv[2] + " (" + success.op + ") as " + success.database_identity);
' "$response_tmp" "$HP_DB_NAME"); then
    rm -f "$response_tmp"
    trap - 0 1 2 15
    die "publish returned an unexpected response"
  fi
  rm -f "$response_tmp"
  trap - 0 1 2 15
  echo "$summary"
}

start_database() {
  ensure_binaries
  ensure_layout
  echo "Starting SpacetimeDB v$VERSION on 127.0.0.1:3700"
  exec "$STANDALONE" start \
    --data-dir "$DATA_DIR" \
    --jwt-priv-key-path "$PRIVATE_DIR/key.pem" \
    --jwt-pub-key-path "$PRIVATE_DIR/pub.pem" \
    --listen-addr 127.0.0.1:3700 \
    --non-interactive
}

dev_server() {
  ensure_binaries
  ensure_owner
  verify_owner
  need_cmd node
  [ -f scripts/cloud-dev.mjs ] || die "missing scripts/cloud-dev.mjs"

  HP_DB_TOKEN=$(owner_token) || die "could not read owner token"
  HP_ORIGIN=${HP_ORIGIN:-http://127.0.0.1:7402}
  if [ "${1:-}" != --test-idp ]; then
    HP_AUTH_ISSUER=${HP_AUTH_ISSUER:-https://auth.spacetimedb.com/oidc}
    if [ -z "${HP_AUTH_CLIENT_ID:-}" ] && [ -f "$PRIVATE_DIR/auth-set.txt" ]; then
      HP_AUTH_CLIENT_ID=$(node -p 'JSON.parse(require("node:fs").readFileSync(process.argv[1])).data.id' "$PRIVATE_DIR/auth-set.txt")
    fi
    [ -n "${HP_AUTH_CLIENT_ID:-}" ] || die "set HP_AUTH_CLIENT_ID or pass --test-idp"
    export HP_AUTH_ISSUER HP_AUTH_CLIENT_ID
  fi
  export HP_DB_URL HP_DB_NAME HP_DB_TOKEN HP_ORIGIN
  exec node scripts/cloud-dev.mjs "$@"
}

if [ $# -lt 1 ]; then
  usage
  exit 1
fi

command_name=$1
shift
case "$command_name" in
  install|provision)
    [ $# -eq 0 ] || { usage; exit 1; }
    install_binaries
    ;;
  start)
    [ $# -eq 0 ] || { usage; exit 1; }
    start_database
    ;;
  publish)
    [ $# -eq 0 ] || { usage; exit 1; }
    publish_module
    ;;
  test)
    [ $# -eq 0 ] || { usage; exit 1; }
    need_cmd node
    verify_owner
    HP_DB_TOKEN=$(owner_token) || die "could not read local owner token"
    export HP_DB_URL HP_DB_NAME HP_DB_TOKEN HP_TEST_DB=1
    if [ "${HP_TEST_ROTATION:-}" = 1 ]; then
      export HP_TEST_PUBLISHER="$identity"
    fi
    exec node --test website/server/db.test.js
    ;;
  dev)
    dev_server "$@"
    ;;
  -h|--help|help)
    usage
    ;;
  *)
    usage
    exit 1
    ;;
esac
