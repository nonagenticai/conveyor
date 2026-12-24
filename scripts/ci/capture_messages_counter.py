#!/usr/bin/env python3
"""Capture the live IRMSG.3.1 receipt: one real POST /v1/messages turn through the
deployed inference-router and the pre/post `inference_router_tokens_total` counters.

The credential is read from a 0600 JSON file (the licences API mint response, or any
object with a `token` member) and is never printed, logged, placed in argv, or written
to the receipt. The receipt records only the redacted identity (token_id, licence,
tenant, expiry) and the measured counters.

Usage:
    python3 scripts/ci/capture_messages_counter.py \
        --mint-file /tmp/ir-msg/mint.json \
        --out docs/evidence/live/messages-counter-2026-12-17.json \
        --tenant-id 01a1cf6d-23af-7e0e-8b07-89c8f06bafb4

The deployed router is reached through an ssh port-forward to one Ready pod
(`kubectl -n inference-router port-forward pod/<pod> 18150:8150 19150:9150`) so the
pre-turn and post-turn scrapes read the same process counter.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

DEFAULT_HOST = ""
DEFAULT_KEY = ""
KUBECONFIG = "/etc/rancher/k3s/k3s.yaml"
METRICS_PORT = 9150
HTTP_PORT = 8150
LOCAL_METRICS_PORT = 19150
LOCAL_HTTP_PORT = 18150
METRIC = "inference_router_tokens_total"
SERIES_RE = re.compile(r"^" + METRIC + r"(\{[^}]*\})?\s+([0-9.eE+-]+)\s*$")


def utc_now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def ssh_kubectl(host: str, key: str, args: str, timeout: int = 30) -> str:
    cmd = [
        "ssh",
        "-i",
        os.path.expanduser(key),
        "-o",
        "BatchMode=yes",
        host,
        f"sudo KUBECONFIG={KUBECONFIG} kubectl {args}",
    ]
    done = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    if done.returncode != 0:
        raise RuntimeError(f"kubectl failed (exit {done.returncode}): {done.stderr.strip()}")
    return done.stdout.strip()


def deployed_identity(host: str, key: str, namespace: str, deployment: str) -> dict:
    image = ssh_kubectl(
        host,
        key,
        f"-n {namespace} get deploy {deployment} -o jsonpath='{{.spec.template.spec.containers[0].image}}'",
    )
    revision = ssh_kubectl(
        host,
        key,
        f"-n {namespace} get deploy {deployment} -o jsonpath='{{.metadata.annotations.deployment\\.kubernetes\\.io/revision}}'",
    )
    config_revision = ssh_kubectl(
        host,
        key,
        f"-n {namespace} get deploy {deployment} -o jsonpath='{{.spec.template.metadata.annotations.config-revision}}'",
    )
    raw_pods = ssh_kubectl(
        host,
        key,
        f"-n {namespace} get pods -l app={namespace} -o jsonpath='{{range .items[*]}}{{.metadata.name}}|{{.status.phase}}|{{.spec.nodeName}}|{{.metadata.uid}}|{{.status.containerStatuses[0].imageID}}{{\"\\n\"}}{{end}}'",
    )
    pods = []
    for line in raw_pods.splitlines():
        if not line.strip():
            continue
        name, phase, node, uid, image_id = (line.split("|", 4) + [""] * 5)[:5]
        pods.append(
            {
                "name": name,
                "phase": phase,
                "node": "redacted",
                "uid": uid,
                "image_id": image_id,
            }
        )
    ready = [p for p in pods if p["name"].startswith(deployment + "-") and p["phase"] == "Running"]
    if not ready:
        raise RuntimeError(f"no Running pod for deployment {deployment}: {pods}")
    pod = sorted(ready, key=lambda p: p["name"])[0]
    return {
        "deployment": deployment,
        "namespace": namespace,
        "image": image,
        "digest": image.rsplit("@", 1)[-1] if "@" in image else None,
        "deployment_revision": revision,
        "config_revision": config_revision,
        "pod": pod,
        "service": "inference-router",
        "service_ports": {"http": HTTP_PORT, "metrics": METRICS_PORT},
    }


def parse_metrics(text: str) -> dict[str, float]:
    series: dict[str, float] = {}
    for line in text.splitlines():
        match = SERIES_RE.match(line.strip())
        if match:
            labels = match.group(1) or ""
            series[METRIC + labels] = float(match.group(2))
    if not series:
        raise RuntimeError("no inference_router_tokens_total series in scrape")
    return series


def scrape_metrics(port: int) -> tuple[dict[str, float], str]:
    url = f"http://127.0.0.1:{port}/metrics"
    with urllib.request.urlopen(url, timeout=10) as response:
        body = response.read().decode("utf-8")
    return parse_metrics(body), url


def wait_for_port(port: int, deadline_s: float = 25.0) -> None:
    deadline = time.monotonic() + deadline_s
    while time.monotonic() < deadline:
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=1):
                return
        except OSError:
            time.sleep(0.25)
    raise RuntimeError(f"port {port} did not open within {deadline_s}s")


def wait_for_metrics(port: int, deadline_s: float = 30.0) -> dict[str, float]:
    deadline = time.monotonic() + deadline_s
    last = None
    while time.monotonic() < deadline:
        try:
            series, _ = scrape_metrics(port)
            return series
        except Exception as error:  # noqa: BLE001 - readiness retry
            last = error
            time.sleep(0.5)
    raise RuntimeError(f"metrics not ready: {last}")


def open_tunnel(host: str, key: str, namespace: str, pod: str) -> subprocess.Popen:
    remote = (
        f"sudo KUBECONFIG={KUBECONFIG} kubectl -n {namespace} port-forward pod/{pod} "
        f"{LOCAL_HTTP_PORT}:{HTTP_PORT} {LOCAL_METRICS_PORT}:{METRICS_PORT}"
    )
    cmd = [
        "ssh",
        "-i",
        os.path.expanduser(key),
        "-o",
        "BatchMode=yes",
        "-o",
        "ExitOnForwardFailure=yes",
        "-L",
        f"{LOCAL_HTTP_PORT}:127.0.0.1:{LOCAL_HTTP_PORT}",
        "-L",
        f"{LOCAL_METRICS_PORT}:127.0.0.1:{LOCAL_METRICS_PORT}",
        host,
        remote,
    ]
    return subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)


def numbers(values: dict[str, float]) -> dict[str, int | float]:
    return {key: int(value) if float(value).is_integer() else value for key, value in values.items()}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mint-file", required=True, help="0600 JSON file with a 'token' member")
    parser.add_argument("--out", required=True)
    parser.add_argument("--host", default=os.environ.get("CONVEYOR_OPERATOR_HOST", DEFAULT_HOST))
    parser.add_argument("--key", default=os.environ.get("CONVEYOR_OPERATOR_KEY", DEFAULT_KEY))
    parser.add_argument("--namespace", default="inference-router")
    parser.add_argument("--deployment", default="inference-router-rust")
    parser.add_argument("--tenant-id", required=True)
    parser.add_argument("--model", default="tier-medium")
    parser.add_argument("--max-tokens", type=int, default=16)
    parser.add_argument(
        "--prompt",
        default="Reply with the single word: ok",
        help="one short user turn",
    )
    parser.add_argument("--operator", default="claude-code (conveyor issue #2961 RUP-SHORTCUT.9)")
    args = parser.parse_args()

    mint_path = Path(args.mint_file)
    mint = json.loads(mint_path.read_text())
    token = mint.get("token", "")
    if not isinstance(token, str) or len(token) != 43:
        raise SystemExit("mint-file does not carry a 43-char licence token")
    credential = {
        "token_id": mint.get("token_id"),
        "license_id": mint.get("license_id"),
        "token_type": mint.get("token_type"),
        "created_at": mint.get("created_at"),
        "expires_at": mint.get("expires_at"),
        "tenant_id": args.tenant_id,
        "app": "inference-router",
        "token_len": len(token),
        "token_sha256_prefix": hashlib.sha256(token.encode()).hexdigest()[:12],
        "raw_token_stored": False,
    }

    identity = deployed_identity(args.host, args.key, args.namespace, args.deployment)
    pod = identity["pod"]["name"]
    tunnel = open_tunnel(args.host, args.key, args.namespace, pod)
    try:
        wait_for_port(LOCAL_METRICS_PORT)
        wait_for_port(LOCAL_HTTP_PORT)
        wait_for_metrics(LOCAL_METRICS_PORT)
        pre_at = utc_now()
        pre, metrics_url = scrape_metrics(LOCAL_METRICS_PORT)

        request_body = {
            "model": args.model,
            "max_tokens": args.max_tokens,
            "messages": [{"role": "user", "content": args.prompt}],
        }
        request_url = f"http://127.0.0.1:{LOCAL_HTTP_PORT}/v1/messages"
        request = urllib.request.Request(
            request_url,
            method="POST",
            data=json.dumps(request_body).encode(),
            headers={
                "Authorization": f"Bearer {token}",
                "Content-Type": "application/json",
                "anthropic-version": "2023-06-01",
            },
        )
        turn_started = utc_now()
        try:
            with urllib.request.urlopen(request, timeout=120) as response:
                status = response.status
                raw = response.read().decode("utf-8")
        except urllib.error.HTTPError as error:
            raw = error.read().decode("utf-8", errors="replace")
            status = error.code
            body = json.loads(raw) if raw.strip().startswith("{") else raw
            turn_finished = utc_now()
            raise SystemExit(
                json.dumps(
                    {
                        "error": "messages call refused",
                        "http_status": status,
                        "body": body,
                        "turn_started": turn_started,
                        "turn_finished": turn_finished,
                    },
                    indent=1,
                )
            )
        turn_finished = utc_now()
        response_body = json.loads(raw) if raw.strip().startswith("{") else raw

        post_at = utc_now()
        post, _ = scrape_metrics(LOCAL_METRICS_PORT)
    finally:
        tunnel.terminate()
        try:
            tunnel.wait(timeout=5)
        except subprocess.TimeoutExpired:
            tunnel.kill()
            tunnel.wait(timeout=5)

    keys = sorted(set(pre) | set(post))
    deltas = {key: post.get(key, 0.0) - pre.get(key, 0.0) for key in keys}
    total_delta = sum(deltas.values())
    positive = total_delta > 0 and any(value > 0 for value in deltas.values())

    receipt = {
        "unit": "conveyor#2961 RUP-SHORTCUT.9 / IRMSG.3.1",
        "scenario": "IRMSG.3.1",
        "claim": (
            "after the image is deployed, one real /v1/messages turn moves "
            "sum(increase(inference_router_tokens_total[10m]))"
        ),
        "observed_at": turn_finished,
        "operator": args.operator,
        "deployed": identity,
        "endpoint": {
            "request_url": request_url,
            "metrics_url": metrics_url,
            "access": (
                f"kubectl -n {args.namespace} port-forward pod/{pod} "
                f"{LOCAL_HTTP_PORT}:{HTTP_PORT} {LOCAL_METRICS_PORT}:{METRICS_PORT} "
                "with ssh -L forwarding both ports (run on the operator host; ssh host/key redacted)"
            ),
        },
        "credential": credential,
        "turn": {
            "http_status": status,
            "request": {
                "method": "POST",
                "path": "/v1/messages",
                "headers": ["authorization: Bearer <redacted>", "anthropic-version: 2023-06-01"],
                "body": request_body,
            },
            "request_sent_at": turn_started,
            "response_received_at": turn_finished,
            "response": response_body,
        },
        "metrics": {
            "name": METRIC,
            "pre_scraped_at": pre_at,
            "post_scraped_at": post_at,
            "pre": numbers(pre),
            "post": numbers(post),
            "delta": numbers(deltas),
            "sum_delta": int(total_delta) if float(total_delta).is_integer() else total_delta,
            "sum_increase_10m": int(total_delta) if float(total_delta).is_integer() else total_delta,
            "assertion": {
                "delta_positive": positive,
                "criterion": "sum of pre/post delta over inference_router_tokens_total series > 0",
            },
        },
        "commands": {
            "identity": (
                f"kubectl -n {args.namespace} get deploy {args.deployment} -o wide; "
                f"kubectl -n {args.namespace} get pods -o wide "
                "(run on the operator host; ssh host/key redacted)"
            ),
            "metrics_pre": f"curl -sS http://127.0.0.1:{LOCAL_METRICS_PORT}/metrics "
            f"| grep '^inference_router_tokens_total'",
            "turn": f"curl -sS -X POST {request_url} -H 'Authorization: Bearer <redacted>' "
            "-H 'Content-Type: application/json' -d '<request body in turn.request.body>'",
            "metrics_post": f"curl -sS http://127.0.0.1:{LOCAL_METRICS_PORT}/metrics "
            f"| grep '^inference_router_tokens_total'",
        },
        "result": "PASS" if positive and status == 200 else "FAIL",
    }

    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(receipt, indent=1, sort_keys=True) + "\n")
    summary = {
        "result": receipt["result"],
        "http_status": status,
        "image": identity["image"],
        "pod": pod,
        "pre": numbers(pre),
        "post": numbers(post),
        "delta": numbers(deltas),
        "sum_delta": receipt["metrics"]["sum_delta"],
        "usage": response_body.get("usage") if isinstance(response_body, dict) else None,
        "out": str(out),
    }
    print(json.dumps(summary, indent=1, sort_keys=True))
    return 0 if receipt["result"] == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main())
