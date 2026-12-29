#!/usr/bin/env python3
"""Sync the committed CONVEYOR-STRATEGY business model graph to the live model, publish, board decide."""
import json
import os
import subprocess
import sys
from pathlib import Path

BASE = Path("/tmp/reopen-2026-12-29/3111")
EV = BASE / "model"
EV.mkdir(parents=True, exist_ok=True)
MODEL_ID = "01a2ab48-538a-7352-9853-81191838d917"
SSH_KEY = os.environ.get("CONVEYOR_SSH_KEY", "")
HOST = os.environ.get("CONVEYOR_SSH_HOST", "")

def invoke(action, payload, if_match=None, actor=None, approval_id=None):
    cmd = [
        "ssh", "-i", SSH_KEY, "-o", "ConnectTimeout=15", HOST,
        "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n conveyor exec -i "
        "deploy/conveyor -c conveyor -- conveyor admin action invoke --tenant nonagentic "
        f"--name {action} --input /dev/stdin",
    ]
    if actor:
        cmd += ["--actor-id", actor]
    if if_match is not None:
        cmd += ["--if-match", str(if_match)]
    if approval_id:
        cmd += ["--approval-id", str(approval_id)]
    p = subprocess.run(cmd, input=json.dumps(payload), capture_output=True, text=True)
    out = p.stdout.strip()
    if p.returncode == 0:
        if out == "null" or out == "":
            return None, ""
        i = out.find("{")
        if i >= 0:
            try:
                return json.loads(out[i:]), ""
            except json.JSONDecodeError as e:
                return None, f"bad json: {e}: {out[i:i+400]}"
        return None, out
    return None, (out[-1200:] + " || " + p.stderr.strip()[-1200:]).strip()

def act(label, action, payload, *, if_match=None, actor=None, approval_id=None, required=True):
    (EV / f"{label}.input.json").write_text(json.dumps(payload, indent=1, sort_keys=True) + "\n")
    out, err = invoke(action, payload, if_match=if_match, actor=actor, approval_id=approval_id)
    (EV / f"{label}.out.txt").write_text(
        (json.dumps(out, indent=1, sort_keys=True) if out is not None else "")
        + "\n---ERR---\n" + err + "\n"
    )
    if out is None and err:
        print(f"FAILED {label} {action}: {err}", flush=True)
        if required:
            sys.exit(1)
    else:
        print(f"ok {label} {action}", flush=True)
    return out

m = json.loads((BASE / "business_hld.json").read_text())
com_e = {e["key"]: e for e in m["elements"]}
live_e = {}
for line in (BASE / "live-elements.tsv").read_text().splitlines():
    if "|" in line and not line.startswith("SET"):
        k, i, v, kind, name = line.split("|", 4)
        live_e[k] = {"id": i, "version": int(v)}
for p in sorted(EV.glob("10-elements_create-*.out.txt")):
    head = p.read_text().split("\n---ERR---\n", 1)[0].strip()
    if head:
        key = p.name[len("10-elements_create-"):-len(".out.txt")]
        d = json.loads(head)
        live_e[key] = {"id": d["id"], "version": d["version"]}
live_v = {}
for line in (BASE / "live-views.tsv").read_text().splitlines():
    if "|" in line and not line.startswith("SET"):
        i, k, n = line.split("|", 2)
        live_v[k] = i
live_objs = {}
for line in (BASE / "live-view-objects.tsv").read_text().splitlines():
    if "|" in line and not line.startswith("SET"):
        vid, vk, oid, ek, pos, bounds = line.split("|", 5)
        live_objs[(vk, ek)] = oid

def layer(k):
    return "strategy" if k.startswith(("c-", "vs-", "st-")) else "business"

phase = sys.argv[1] if len(sys.argv) > 1 else "all"

if phase in ("all", "elements"):
    for k in sorted(com_e):
        if k in live_e:
            continue
        e = com_e[k]
        payload = {
            "model_id": MODEL_ID,
            "kind": e["kind"],
            "name": e["name"],
            "documentation": e.get("documentation", ""),
            "meta": {"layer": layer(k), "authoring_key": k},
        }
        out = act(f"10-elements_create-{k}", "model_elements.create", payload)
        live_e[k] = {"id": out["id"], "version": out["version"]}
    # st-14 update
    st = com_e["st-14"]
    le = live_e["st-14"]
    payload = {
        "id": le["id"],
        "name": st["name"],
        "documentation": st.get("documentation", ""),
        "meta": {"layer": "strategy", "authoring_key": "st-14"},
    }
    out = act("11-elements_update-st-14", "model_elements.update", payload, if_match=le["version"])
    live_e["st-14"]["version"] = out["version"]

if phase in ("all", "relationships"):
    # refresh element ids from disk evidence if resuming
    for k in com_e:
        if k not in live_e:
            p = EV / f"10-elements_create-{k}.out.txt"
            if p.exists():
                head = p.read_text().split("\n---ERR---\n", 1)[0].strip()
                if head:
                    d = json.loads(head)
                    live_e[k] = {"id": d["id"], "version": d["version"]}
    # existing relationship keys from live (published revision)
    raw = (BASE / "live-rev-content.txt").read_text().split("\n", 1)[1]
    rev = json.loads(raw)
    live_rel_keys = {(r.get("meta") or {}).get("authoring_key") for r in rev["relationships"]}
    # include any created in this session
    rel_ids = {}
    for p in sorted(EV.glob("20-relationships_create-*.out.txt")):
        head = p.read_text().split("\n---ERR---\n", 1)[0].strip()
        if head:
            key = p.name[len("20-relationships_create-"):-len(".out.txt")]
            rel_ids[key] = json.loads(head)["id"]
    for r in m["relationships"]:
        if r["key"] in live_rel_keys or r["key"] in rel_ids:
            continue
        payload = {
            "model_id": MODEL_ID,
            "kind": r["kind"],
            "source_id": live_e[r["source"]]["id"],
            "target_id": live_e[r["target"]]["id"],
            "meta": {"authoring_key": r["key"]},
        }
        out = act(f"20-relationships_create-{r['key']}", "model_relationships.create", payload)
        rel_ids[r["key"]] = out["id"]

if phase in ("all", "views"):
    for v in m["views"]:
        vk = v["key"]
        vid = live_v[vk]
        for o in v["objects"]:
            if (vk, o["element"]) in live_objs:
                continue
            payload = {
                "view_id": vid,
                "element_id": live_e[o["element"]]["id"],
                "kind": "element",
                "bounds": o["bounds"],
                "style": {},
                "position": o["position"],
            }
            out = act(f"30-view_objects_create-{vk}-{o['element']}", "view_objects.create", payload)
            live_objs[(vk, o["element"])] = out["id"]
    # relationships ids: from evidence
    rel_ids = {}
    for p in sorted(EV.glob("20-relationships_create-*.out.txt")):
        head = p.read_text().split("\n---ERR---\n", 1)[0].strip()
        if head:
            key = p.name[len("20-relationships_create-"):-len(".out.txt")]
            rel_ids[key] = json.loads(head)["id"]
    # existing relationship keys from live
    raw = (BASE / "live-rev-content.txt").read_text().split("\n", 1)[1]
    rev = json.loads(raw)
    for r in rev["relationships"]:
        key = (r.get("meta") or {}).get("authoring_key")
        rel_ids.setdefault(key, r["id"])
    rel_by_key = {r["key"]: r for r in m["relationships"]}
    # live connections
    live_conns = set()
    for line in (BASE / "live-view-connections.tsv").read_text().splitlines():
        if "|" in line and not line.startswith("SET"):
            vk, rk, sk, tk, cid = line.split("|", 4)
            live_conns.add((vk, rk))
    for p in sorted(EV.glob("31-view_connections_create-*.out.txt")):
        head = p.read_text().split("\n---ERR---\n", 1)[0].strip()
        if head:
            # name: 31-view_connections_create-<viewkey>-<relkey>.out.txt
            stem = p.name[len("31-view_connections_create-"):-len(".out.txt")]
            vk, rk = stem.rsplit("-brel-", 1)
            live_conns.add((vk, "brel-" + rk))
    for v in m["views"]:
        vk = v["key"]
        vid = live_v[vk]
        for rk in v["connections"]:
            if (vk, rk) in live_conns:
                continue
            r = rel_by_key[rk]
            payload = {
                "view_id": vid,
                "relationship_id": rel_ids[rk],
                "source_object_id": live_objs[(vk, r["source"])],
                "target_object_id": live_objs[(vk, r["target"])],
                "bendpoints": [],
                "style": {},
            }
            act(f"31-view_connections_create-{vk}-{rk}", "view_connections.create", payload)
            live_conns.add((vk, rk))

if phase in ("all", "publish"):
    out = act("40-models_validate", "models.validate", {"id": MODEL_ID})
    print("validate:", json.dumps(out)[:300], flush=True)
    out = act("41-models_publish", "models.publish", {"id": MODEL_ID}, if_match=3)
    print("publish:", json.dumps(out)[:600], flush=True)
