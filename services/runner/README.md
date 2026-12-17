# Hall Pass execution runner

Private execution service for untrusted student programs. The service never runs student source on the Node host. It verifies a rootless runtime before execution and sends source into a freshly created Docker or Podman container with no network, a read-only root filesystem, a non-root numeric user, dropped capabilities, `no-new-privileges`, tmpfs workspaces, CPU/memory/PID/file limits, and an external wall-clock timeout.

Supported languages: `python`, `javascript`, `typescript`, `rust`, `go`, `cpp`, `c`. Requires Node.js 22 or newer for the service and portal client.

## Provision the sandbox host

Use a dedicated machine or VM. Docker or Podman must be rootless with cgroup v2 resource control; provisioning refuses rootful runtimes. The CLI may use a remote rootless context through the normal `DOCKER_HOST` / context environment.

```sh
cd services/runner
HP_RUNNER_RUNTIME=docker node provision.mjs   # or HP_RUNNER_RUNTIME=podman
```

Provisioning pulls the locked image references in `images.lock.json`, records their immutable registry digests, pins the container script hash, and atomically writes `provisioned.lock.json`. The runner uses only those digest references and fails closed without this file or if either pin changes. Re-run provisioning and restart the service deliberately when upgrading images or the script.

## Run the service

```sh
cd services/runner
HP_RUNNER_TOKEN="$(node -e 'console.log(require("node:crypto").randomBytes(32).toString("hex"))')" \
HP_RUNNER_HOST=127.0.0.1 \
HP_RUNNER_PORT=7410 \
node server.js
```

Use a long random token shared only with the portal. For a remote sandbox, bind a private interface or enable direct TLS:

```sh
HP_RUNNER_TLS_KEY=/run/secrets/runner-key.pem \
HP_RUNNER_TLS_CERT=/run/secrets/runner-cert.pem \
HP_RUNNER_HOST=10.0.0.8 \
HP_RUNNER_PORT=7410 \
HP_RUNNER_TOKEN=... \
node server.js
```

Portal configuration:

```sh
HP_RUNNER_URL=http://127.0.0.1:7410   # https://runner-private:7410 with TLS
HP_RUNNER_TOKEN=...
```

Optional service limits: `HP_RUNNER_MAX_CONCURRENCY` (default 4), `HP_RUNNER_RATE_PER_MINUTE` (default 120), `HP_RUNNER_BODY_BYTES` (default 524288). Execution limits are fixed in `sandbox.js`: 12 seconds, 64 KiB source, 16 KiB stdin, 64 KiB stdout/stderr capture each.

## API

`POST /run` with `Authorization: Bearer <token>` and JSON `{language,source,stdin}`. Returns `{stdout,stderr,exitCode}`. `GET /healthz` is unauthenticated liveness only; `GET /readyz` requires the token and checks the container runtime. All other input validation, runtime, or provisioning failures fail closed with non-2xx responses.

## Test

The unit tests do not require Docker and do not execute student source. From the repository root:

```sh
node --test services/runner/*.test.js
```

After provisioning on a real rootless sandbox host, smoke-test manually:

```sh
curl -fsS -X POST "$HP_RUNNER_URL/run" \
  -H "authorization: Bearer $HP_RUNNER_TOKEN" \
  -H 'content-type: application/json' \
  --data '{"language":"python","source":"print(2+2)"}'
```

Expected output: `{"stdout":"4\n","stderr":"","exitCode":0}`.
