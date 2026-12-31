#!/usr/bin/env bash
# @verify=redo-212 — the scientific cutover is re-verified read-only at the package head (#1656 P3).
# #1656 P3 (#212): the scientific cutover — one declaration of the image, the evidence record,
# and the live deployment re-probed read-only.
#
# The original delivery (PRs #217/#331) left the matrix row, the smoke and the live cutover with
# no committed check. This one reads the row from `service-images-affected.py --describe` (the
# single declaration, never a second copy), requires one evidence row per P1–P4 Verify, and
# re-probes the deployment. READ-ONLY: no apply, rollout, scale, restart or migration.
#
# The live block uses the documented kubectl access (ssh to the operator's kubectl host,
# OPERATOR_SSH_TARGET). Where that is
# refused — every GitHub-hosted CI run — the exact refusal is recorded as `SKIP scientific-live`
# and the local assertions alone decide the exit status. On the operator host the live probes
# run and drift (a tag-not-digest pin, a Python image, failed readiness, a changed stats shape,
# a moved reference retirement) is a failure.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

failures=0
pass() { printf 'ok   %s: %s\n' "$1" "$2"; }
fail() { printf 'FAIL %s: %s\n' "$1" "$2" >&2; failures=$((failures + 1)); }
skip() { printf 'SKIP %s: %s\n' "$1" "$2"; }

# ── local: the matrix row and its smoke come from one declaration ─────────────────────────────
row="$(python3 -I scripts/ci/service-images-affected.py --describe conveyor-scientific)"
if python3 -I - "$row" <<'PY'
import json, sys

row = json.loads(sys.argv[1])
want = "conveyor-scientific"
assert row["package"] == want and row["bin"] == want and row["image"] == want, row
assert row.get("smoke") == "--check-lock", row
assert "scientific-processor" not in json.dumps(row), row
PY
then
  pass scientific-row "package/bin/image=conveyor-scientific, smoke=--check-lock, never scientific-processor"
else
  fail scientific-row "the --describe row is not the scientific contract: $row"
fi

selected="$(printf 'apps/scientific/src/router/stats.rs\n' | python3 -I scripts/ci/service-images-affected.py)"
if python3 -I - "$selected" <<'PY'
import json, sys

bins = [row["bin"] for row in json.loads(sys.argv[1]).get("include", [])]
assert bins == ["conveyor-scientific"], bins
PY
then
  pass scientific-select "apps/scientific/ selects exactly conveyor-scientific"
else
  fail scientific-select "selection for apps/scientific/ is $selected"
fi

# The publish job must consume the declared smoke and the classifier's row set, not a second copy.
workflow=.github/workflows/ci-public.yml
if grep -qF "SMOKE: \${{ matrix.smoke || '' }}" "$workflow" &&
   grep -qF 'docker run --rm "$IMG" "$SMOKE"' "$workflow" &&
   grep -qF 'matrix: ${{ fromJSON(needs.classify.outputs.service_matrix) }}' "$workflow"; then
  pass scientific-smoke "the publish job runs the row's declared smoke (--check-lock)"
else
  fail scientific-smoke "the publish job no longer consumes matrix.smoke / service_matrix"
fi

# The captured stats contract is in the tree; the live shape is re-probed below.
if grep -qF 'path = "/api/stats/confidence-interval"' apps/scientific/src/router/stats.rs; then
  pass scientific-contract "POST /api/stats/confidence-interval is the captured contract"
else
  fail scientific-contract "the confidence-interval route is missing from the contract"
fi

# One row per P1–P4 Verify, each naming its command and output.
evidence=docs/evidence/2026-11-16-scientific-cutover.md
missing=""
for id in P1.1 P1.2 P2.1 P2.2 P2.3 P3.1 P3.2 P4.1; do
  pattern="^\| \`${id//./\\.}\` \|"
  grep -qE "$pattern" "$evidence" || missing="$missing $id"
done
if [ -z "$missing" ]; then
  pass scientific-evidence "one evidence row per P1.1-P4.1 Verify"
else
  fail scientific-evidence "no evidence row for:$missing"
fi

# ── live: the deployment contract, read-only, only when the documented access answers ─────────
operator_key="${OPERATOR_SSH_KEY:-}"
operator_target="${OPERATOR_SSH_TARGET:-}"
remote() {
  [ -n "$operator_target" ] || { echo "OPERATOR_SSH_TARGET is not set"; return 255; }
  if [ -n "$operator_key" ]; then
    ssh -i "$operator_key" -o BatchMode=yes -o ConnectTimeout=8 \
      -o StrictHostKeyChecking=accept-new "$operator_target" "$@"
  else
    ssh -o BatchMode=yes -o ConnectTimeout=8 -o StrictHostKeyChecking=accept-new \
      "$operator_target" "$@"
  fi
}
kube="sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n scientific-processor"
probe () { remote "$kube get $1 -o jsonpath='$2'"; }

if reason="$(remote "$kube get deploy scientific-processor -o name" 2>&1)" && [ -n "$reason" ]; then
  live=1
else
  live=0
  skip scientific-live "documented kubectl access refused: $(printf '%s' "$reason" | head -1)"
fi

if [ "$live" = 1 ]; then
  image="$(probe 'deploy scientific-processor' '{.spec.template.spec.containers[0].image}')"
  case "$image" in
    ghcr.io/nonagenticai/conveyor-scientific@sha256:*)
      pass scientific-pin "$image" ;;
    *)
      fail scientific-pin "not an index-digest pin of conveyor-scientific: $image" ;;
  esac

  desired="$(probe 'deploy scientific-processor' '{.spec.replicas}')"
  ready="$(probe 'deploy scientific-processor' '{.status.readyReplicas}')"
  if [ "${desired:-0}" -ge 1 ] && [ "${ready:-0}" -eq "${desired:-0}" ]; then
    pass scientific-readiness "ready/desired replicas = ${ready:-0}/${desired:-0}"
  else
    fail scientific-readiness "ready/desired replicas = ${ready:-0}/${desired:-0}"
  fi

  pod="$(probe 'pods' '{.items[0].status.containerStatuses[0].ready}/{.items[0].status.containerStatuses[0].restartCount}')"
  if [ "$pod" = "true/0" ]; then
    pass scientific-pod "pod ready=true restarts=0"
  else
    fail scientific-pod "pod ready/restarts = $pod"
  fi

  secret_refs="$(probe 'deploy scientific-processor' '{range .spec.template.spec.containers[0].envFrom[*]}{.secretRef.name}{" "}{end}')"
  env_ref="$(probe 'deploy scientific-processor' '{.spec.template.spec.containers[0].env[?(@.name=="SCIENTIFIC_PROCESSOR_DOWNSTREAM_LICENSE_TOKEN")].valueFrom.secretKeyRef.name}')"
  if [[ "$secret_refs" == *scientific-processor-secrets* && "$env_ref" == "scientific-processor-secrets" ]]; then
    pass scientific-secret "the existing scientific-processor-secrets Secret is still referenced"
  else
    fail scientific-secret "secret refs = '$secret_refs' envFrom = '$env_ref'"
  fi

  images="$(probe 'deploy' '{range .items[*]}{.metadata.name}{" "}{.spec.template.spec.containers[*].image}{"\n"}{end}')"
  python_image=0
  while IFS= read -r line; do
    [ -n "$line" ] || continue
    case "$line" in
      *' ghcr.io/nonagenticai/conveyor-scientific@sha256:'*) ;;
      *) python_image=1 ;;
    esac
  done <<< "$images"
  if [ "${python_image:-0}" = 0 ]; then
    pass scientific-namespace "every Deployment image is conveyor-scientific by digest"
  else
    fail scientific-namespace "a Deployment no longer runs conveyor-scientific: $images"
  fi

  # One port-forward carries both HTTP probes; the licence is the Deployment's own, read from
  # its Secret and never printed.
  live_report="$(remote 'bash -s' 2>&1 <<'REMOTE'
set -u
K="sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n scientific-processor"
PORT=18908
if ss -ltn 2>/dev/null | grep -q ":$PORT "; then echo "probe_error=port $PORT busy"; exit 0; fi
$K port-forward deploy/scientific-processor "$PORT:8808" >/tmp/scientific-pf.$$.log 2>&1 &
pf=$!
trap 'kill "$pf" 2>/dev/null; rm -f /tmp/scientific-*.$$' EXIT
i=0
until curl -fsS -o /dev/null "http://127.0.0.1:$PORT/health" 2>/dev/null; do
  i=$((i + 1))
  if [ "$i" -ge 15 ]; then
    echo "probe_error=port-forward did not answer: $(head -1 /tmp/scientific-pf.$$.log 2>/dev/null)"
    exit 0
  fi
  sleep 1
done
echo "health_http=$(curl -sS -o /tmp/scientific-health.$$ -w '%{http_code}' "http://127.0.0.1:$PORT/health")"
echo "health_body=$(cat /tmp/scientific-health.$$)"
ref=$($K get deploy scientific-processor -o jsonpath='{.spec.template.spec.containers[0].env[?(@.name=="SCIENTIFIC_PROCESSOR_DOWNSTREAM_LICENSE_TOKEN")].valueFrom.secretKeyRef.name}')
key=$($K get deploy scientific-processor -o jsonpath='{.spec.template.spec.containers[0].env[?(@.name=="SCIENTIFIC_PROCESSOR_DOWNSTREAM_LICENSE_TOKEN")].valueFrom.secretKeyRef.key}')
tok=$($K get secret "$ref" -o jsonpath="{.data.$key}" | base64 -d)
echo "stats_http=$(curl -sS -o /tmp/scientific-stats.$$ -w '%{http_code}' \
  -H "X-Tenant-Id: Bearer $tok" -H 'content-type: application/json' \
  --data '{"values":[1.0,2.0,3.0,4.0,5.0],"confidence_level":0.95,"method":"normal"}' \
  "http://127.0.0.1:$PORT/api/stats/confidence-interval")"
echo "stats_body=$(cat /tmp/scientific-stats.$$)"
unset tok
REMOTE
)"
  if python3 -I - "$live_report" <<'PY'
import json, sys

report = {}
for line in sys.argv[1].splitlines():
    key, sep, value = line.partition("=")
    if sep and key in {"health_http", "health_body", "stats_http", "stats_body", "probe_error"}:
        report[key] = value
assert not report.get("probe_error"), report.get("probe_error")
assert report.get("health_http") == "200", report
assert '"status":"healthy"' in report.get("health_body", ""), report
assert report.get("stats_http") == "200", report
body = json.loads(report["stats_body"])
want = {
    "mean": 3.0,
    "ci_lower": 1.036757,
    "ci_upper": 4.963243,
    "confidence_level": 0.95,
    "method": "normal",
}
for name, value in want.items():
    assert body.get(name) == value, (name, body)
PY
  then
    pass scientific-health-stats "health 200 status=healthy; stats 200 with the captured interval"
  else
    fail scientific-health-stats "live probe: $(printf '%s' "$live_report" | tr '\n' ' ' | cut -c1-240)"
  fi

  # P3.2: the owner's retirement procedure renames the reference to <repo>-archive, transfers it
  # to nonagenticai-archive and republishes a clean public tree under the original name. The
  # archived original is therefore the archive-org repository, untouched since before the
  # transfer; the original name is the clean republish (not archived by design).
  gh_bin=gh
  [ -x /opt/homebrew/bin/gh ] && gh_bin=/opt/homebrew/bin/gh
  if retire="$("$gh_bin" api repos/nonagenticai-archive/scientific-processor-archive --jq '{private,archived,pushed_at,created_at}' 2>&1)" &&
     publish="$("$gh_bin" api repos/nonagenticai/scientific-processor --jq '{private,archived,created_at}' 2>&1)" &&
     python3 -I - "$retire" "$publish" <<'PY'
import json, sys

archive = json.loads(sys.argv[1])
public = json.loads(sys.argv[2])
assert archive["private"] is True, archive
assert archive["pushed_at"].startswith("2026-11-04"), archive
assert public["private"] is False, public
assert public["created_at"].startswith("2026-11-18T09:15:54"), public
PY
  then
    pass scientific-retired "reference history private in nonagenticai-archive (pushed 2026-11-04); original name is the clean republish (2026-11-18T09:15:54Z)"
  else
    fail scientific-retired "reference retirement moved: archive=$retire republish=$publish"
  fi
fi

if [ "$failures" -gt 0 ]; then
  echo "scientific cutover: $failures failure(s)" >&2
  exit 1
fi
echo "scientific cutover: OK"
