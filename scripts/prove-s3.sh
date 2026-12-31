#!/usr/bin/env bash
# Prove the S3 wire (SPEC_V2 §11.10; T13 P1) against a throwaway S3-compatible server (RustFS)
# that accepts SSE-S3 AES256.
#
# Why this exists: `minio/minio` is no longer pullable on this box (MinIO removed its Docker Hub
# images and quay.io answers 401 to an anonymous pull), so the suite runs `object_store`'s
# in-memory backend. That proves the trait and the key scheme, never endpoint, path-style
# addressing, SigV4 or server-side encryption. RustFS is an S3-compatible server that does pull;
# the `RUSTFS_SSE_S3_MASTER_KEY` below gives it a throwaway 32-byte SSE-S3 master key so every
# sealed write's `x-amz-server-side-encryption: AES256` is accepted, and the bucket is created
# with the image's own `rc` client because the `ObjectStore` trait has no create-bucket.
#
# The in-memory backend is refused: a green run here means bytes crossed a socket and were
# signed. No encryption-disable switch exists; the sealed adapter always requests SSE-S3.
#
# It compiles the conveyor-actions tests, so it runs only on a GitHub-hosted runner (CON-08: no
# local Rust compilation; a self-hosted runner is local hardware too). Record the receipt with:
#   gh workflow run gate-evidence.yml --ref <branch> \
#     -f run_rust_gates=false -f run_walk_gate=false -f s3_wire_proof=true
#
# Usage: scripts/prove-s3.sh [--record <path>]   (leaves nothing behind)
#   --record <path>  also write the executed wire-proof receipt JSON at <path>
set -euo pipefail
if [ "${GITHUB_ACTIONS:-}" != "true" ] || [ "${RUNNER_ENVIRONMENT:-}" != "github-hosted" ]; then
  echo "prove-s3: refused: this compiles Rust, which never happens on local hardware (CON-08); dispatch gate-evidence.yml with s3_wire_proof=true" >&2
  exit 3
fi
if [ -f "$HOME/.cargo/env" ]; then
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi
cd "$(dirname "$0")/.."

if [ "${CONVEYOR_S3_BACKEND:-}" = "memory" ]; then
  echo "prove-s3: refused: CONVEYOR_S3_BACKEND=memory selects the in-memory backend; this proof needs a real S3-compatible endpoint" >&2
  exit 1
fi
# The proof endpoint is a real socket; never let an ambient test-backend selector leak into it.
unset CONVEYOR_S3_BACKEND

RECORD=""
if [ "${1:-}" = "--record" ]; then
  [ "$#" -eq 2 ] || { echo "prove-s3: --record needs a path" >&2; exit 2; }
  RECORD="$2"
elif [ "$#" -ne 0 ]; then
  echo "prove-s3: unknown argument: $1" >&2
  exit 2
fi

NAME="conveyor-s3-proof-$$"
PORT="${S3_PROOF_PORT:-9000}"
IMAGE="${RUSTFS_IMAGE:-mirror.gcr.io/rustfs/rustfs:1.1.0}"
BUCKET=conveyor-documents
# A throwaway 32-byte base64 key for the proof server only; it is not a deployed credential.
SSE_S3_MASTER_KEY="$(python3 -I -c 'import base64; print(base64.b64encode(b"0123456789abcdef0123456789abcdef").decode())')"

cleanup() {
  docker rm -f "$NAME" >/dev/null 2>&1 || true
}
trap cleanup EXIT

# No host bind mount: the image's `/data` is already owned by its `rustfs` user. A host
# `mktemp` directory mounted over it is owned by the runner and the server exits with
# "File access denied". The container layer is discarded with `docker rm -f` on exit.
docker run -d --name "$NAME" -p "127.0.0.1:$PORT:9000" \
  -e RUSTFS_ACCESS_KEY=conveyor \
  -e RUSTFS_SECRET_KEY=conveyor-dev-secret \
  -e RUSTFS_SSE_S3_MASTER_KEY="$SSE_S3_MASTER_KEY" \
  "$IMAGE" >/dev/null

ready=0
for _ in $(seq 1 120); do
  if curl -fsS -o /dev/null "http://127.0.0.1:$PORT/health" 2>/dev/null; then
    ready=1
    break
  fi
  sleep 0.5
done
[ "$ready" = 1 ] || { echo "the S3 server never became healthy" >&2; docker logs "$NAME" >&2; exit 1; }

# `/health` answers before the IAM layer is ready, so the alias is retried rather than assumed.
aliased=0
for _ in $(seq 1 120); do
  if docker exec "$NAME" rc alias set conveyor-proof "http://127.0.0.1:9000" conveyor conveyor-dev-secret >/dev/null 2>&1; then
    aliased=1
    break
  fi
  sleep 0.5
done
[ "$aliased" = 1 ] || { echo "the S3 server never accepted its credentials" >&2; docker logs "$NAME" >&2; exit 1; }
docker exec "$NAME" rc bucket create "conveyor-proof/$BUCKET" >/dev/null

export CONVEYOR_S3_ENDPOINT="http://127.0.0.1:$PORT"
export CONVEYOR_S3_ACCESS_KEY=conveyor
export CONVEYOR_S3_SECRET_KEY=conveyor-dev-secret
export CONVEYOR_S3_BUCKET="$BUCKET"

# Both module groups run un-ignored in the merged integration-test binary (#1893): the child
# half of tool_job_storage is the parent's re-exec by its module-qualified exact name.
cargo test -p conveyor-actions --test integration s3_wire:: -- --nocapture
cargo test -p conveyor-actions --test integration tool_job_storage:: -- --nocapture

if [ -n "$RECORD" ]; then
  python3 -I - "$RECORD" "$BUCKET" <<'PY'
import datetime, hashlib, json, os, subprocess, sys
from pathlib import Path

record = Path(sys.argv[1])
bucket = sys.argv[2]

def digest(path):
    blob = Path(path).read_bytes()
    return "sha256:" + hashlib.sha256(blob).hexdigest()

test_files = [
    "crates/actions/tests/s3_wire.rs",
    "crates/actions/tests/tool_job_storage.rs",
]
source_files = [
    "crates/actions/src/integrations/objects.rs",
    "crates/actions/src/storage.rs",
    "crates/actions/src/storage_actions.rs",
    "scripts/prove-s3.sh",
]
commit = subprocess.run(
    ["git", "rev-parse", "HEAD"], capture_output=True, text=True, check=False
).stdout.strip()
evidence = {
    "schema": "s3-wire-proof/v1",
    "script": "scripts/prove-s3.sh",
    "backend": "rustfs",
    "sse": "AES256",
    "bucket": bucket,
    "marker": "S3_WIRE_PROVEN",
    "exit": 0,
    "tests": [
        "crates/actions/tests/s3_wire.rs::the_s3_wire_round_trips_over_http_with_sigv4",
        "crates/actions/tests/s3_wire.rs::the_job_storage_adapter_round_trips_under_the_tenant_prefix",
        "crates/actions/tests/tool_job_storage.rs::a_job_storage_round_trip_survives_a_new_process",
    ],
    "test_files": {path: digest(path) for path in test_files},
    "source_files": {path: digest(path) for path in source_files},
    "commit": commit,
    "runner": {
        "environment": os.environ["RUNNER_ENVIRONMENT"],
        "run_id": os.environ.get("GITHUB_RUN_ID", ""),
    },
    "recorded_at": datetime.datetime.now(datetime.timezone.utc).isoformat(),
}
record.parent.mkdir(parents=True, exist_ok=True)
record.write_text(json.dumps(evidence, indent=2) + "\n", encoding="utf-8")
print(f"prove-s3: wrote {record}")
PY
fi

printf '\nS3_WIRE_PROVEN\n'
