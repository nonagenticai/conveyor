#!/usr/bin/env python3
"""#2084 P3 — the scratch-tenant probe for the destructive and spend actions.

Every destructive (46) action this build serves and the measured spend (10) set are declared
here with the fixture that proves it: setup -> approval (request + decide) -> invoke ->
read-back -> cleanup,
run through the operator path against ONE scratch tenant.  The programme tenant is refused
before any invocation, by name and by slug, and the refusal is proven offline.

Transport (the same shape as scripts/programme-record.py, copied so one change to the pod
naming does not silently diverge):

  ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 "$CONVEYOR_HOST" \
    sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n "$CONVEYOR_NAMESPACE" \
    exec -i -c "$CONVEYOR_CONTAINER" "$CONVEYOR_DEPLOY" -- conveyor admin action invoke \
    --tenant "$TENANT" --name ACTION --input /dev/stdin \
    [--approval-id UUID] [--actor-id UUID]

JSON goes in on stdin; pretty JSON comes out on stdout.  `--actor-id` must name an ACTIVE
member of the tenant (apps/server/src/admin/action.rs `new_as`).  The gate policy on the
scratch tenant is `approver_kind=rule, required=1, self_approval=forbidden`; because the store's
decision writer refuses a requester deciding their own gate (store/src/approval.rs), the
requester and the decider are separate flags (`--request-actor-id`, `--decide-actor-id`) and
neither is required: the tenant default service actor is used when they are absent.

Modes
-----
  --self-test                  offline; no network, no subprocess.  Proves the tenant guard
                               refuses `nonagentic` and every slug that is not the scratch
                               tenant BEFORE a transport is built (WRITE.6), that the fixture
                               table is the measured 46 + 10 set with exact classes, and that a
                               setup -> approval -> invoke -> read-back -> cleanup round trip
                               writes the receipt WRITE.5 requires.  A residual can never be
                               reported as proven.
  --live --tenant SLUG         the real round trip, one receipt JSON per action under
      [--limit N]              docs/evidence/scratch-probes/<UTC-stamp>/ plus summary.json.
      [--class destructive|spend]
      [--only ACTION]...
      [--stamp TS]
      [--dry-run]              no invocation at all: every receipt is a plan (mode "plan",
                               proven false) the parent reviews before the first live run.
  --summary                    offline counts: class, approval, dry-run, executable/residual
                               and the residual reasons grouped.  Populates WRITE.7.

A residual fixture carries a measured obstacle and is never invoked: its receipt records the
reason, no approval id and no read-back, and proven is false.  "No executor is configured",
"the read-back is not implemented" and "the prerequisite the scratch tenant lacks" are the
three groups; the exact wording is per action in FIXTURES.

Python 3 stdlib only; no shell strings, no network libraries.
"""

import argparse
import base64
import json
import os
import re
import struct
import subprocess
import sys
from datetime import datetime, timezone

# ── the one scratch tenant ──────────────────────────────────────────────────────────────

SCRATCH_TENANT = "claims-scratch-conveyor"
SCRATCH_TENANT_ID = "01a26140-c077-7792-9a9f-5e71bf388c6a"
#: The programme tenant, refused by name.  It must never be a probe target.
PROGRAMME_TENANT = "nonagentic"

DEFAULT_NAMESPACE = "conveyor"
DEFAULT_DEPLOY = "deploy/conveyor"
DEFAULT_CONTAINER = "conveyor"

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
#: SCRATCH_PROBES_EVIDENCE_ROOT redirects the receipts (a rehearsal, a test); the default is
#: the repository's own evidence tree.
EVIDENCE_ROOT = (os.environ.get("SCRATCH_PROBES_EVIDENCE_ROOT")
                 or os.path.join(REPO_ROOT, "docs", "evidence", "scratch-probes"))

# ── the measured action sets (context for #2084, P3) ────────────────────────────────────

#: The registry's `effect = "destructive"` set: parsed from the committed `#[crate::action(...)]`
#: declarations and manual `ActionSpec`s under crates/actions/src (the same parse
#: scripts/build-walk-coverage.py froze into docs/evidence/walk-census.json).
DESTRUCTIVE_ACTIONS = frozenset({
    "architecture.artifacts_delete", "authority.autonomy_set", "authority.halt_set",
    "benefits.delete", "benefits.unlink", "cadences.delete", "cards.archive",
    "channels.unbind", "comments.delete", "custom_fields.clear_value",
    "custom_fields.delete", "documents.delete", "eval_cases.delete",
    "eval_metrics.delete", "evals.retire", "labels.delete",
    "model_elements.delete", "model_relationships.delete", "model_views.delete",
    "models.delete", "ops.k8s_flag_flip", "ops.host_restart_unit", "ops.mitigate",
    "ops.k8s_restart", "ops.k8s_rollback", "ops.k8s_scale", "pm.close",
    "project_dependencies.delete", "projects.close", "projects.deliverable_delete",
    "prompt_recipes.discard", "registers.delete",
    "repositories.delete", "repositories.unlink", "secrets.delete", "secrets.rotate",
    "stakeholders.delete", "stakeholders.profile_delete", "task_lists.delete",
    "tasks.delete", "trace_links.delete", "tranches.delete", "view_connections.delete",
    "view_objects.delete", "wbs.delete", "webhooks.delete",
})

SPEND_ACTIONS = frozenset({
    "media.captions", "media.generate_image", "media.generate_svg",
    "media.generate_video", "media.transcribe", "produce.brief", "produce.redesign",
    "produce.script", "produce.speech", "produce.storyboard",
})

#: The destructive actions the engine lets a dry run precede (the wrapper `ops.mitigate` proves
#: its inner verb; a no-action mitigation needs none — approvals.rs `require_ops_dry_run_tx`).
DRY_RUN_CAPABLE = frozenset({
    "ops.k8s_restart", "ops.k8s_scale", "ops.k8s_rollback", "ops.k8s_flag_flip",
    "ops.host_restart_unit", "ops.mitigate",
})

#: Destructive actions whose handler calls `require_precondition_with` (If-Match / `_version`)
#: on the row it removes: their invoke input and any cleanup of them must carry `_version`.
PRECONDITIONED_ACTIONS = frozenset({
    "architecture.artifacts_delete", "benefits.delete", "benefits.unlink",
    "cadences.delete", "cards.archive",
    "cards.unarchive", "comments.delete", "custom_fields.delete", "documents.delete",
    "labels.delete", "model_elements.delete", "model_relationships.delete",
    "model_views.delete", "models.delete", "projects.deliverable_delete",
    "registers.delete", "repositories.delete",
    "secrets.delete", "secrets.rotate", "stakeholders.delete",
    "stakeholders.profile_delete", "task_lists.delete", "tasks.delete",
    "tranches.delete", "wbs.delete", "webhooks.delete",
})

#: Read actions may return log records ahead of the payload (programme-record.py's reason).
NOT_FOUND_MARKERS = ("not found", "not_found", "resource_not_found", "no such", "404")

# ── fixture helpers ─────────────────────────────────────────────────────────────────────

# Placeholders: "${setup.<i>.<path>}", "${prev.<path>}", "${invoke.<path>}",
# "${invoke_input.<path>}", "${stamp}", "${stamp_lower}", "${tenant_id}".  A bare "${...}" keeps
# the referenced JSON type; inside a longer string it is rendered with str().  `stamp_lower` is
# the stamp lowercased for the organisation keys, whose grammar forbids uppercase.
_REF = re.compile(r"\$\{([^}]+)\}")


def get_path(value, path):
    """Resolve `a.b[0].c` against a JSON value; KeyError/IndexError when it does not exist."""
    cursor = value
    for name, index in re.findall(r"([^.\[\]]+)|\[(\d+)\]", path):
        if name:
            if not isinstance(cursor, dict) or name not in cursor:
                raise KeyError(f"no {name!r} at {path!r}")
            cursor = cursor[name]
        else:
            if not isinstance(cursor, list) or int(index) >= len(cursor):
                raise IndexError(f"no index {index} at {path!r}")
            cursor = cursor[int(index)]
    return cursor


def resolve_refs(value, ctx):
    """Replace every ${...} reference in a JSON document with its resolved value."""
    if isinstance(value, str):
        whole = _REF.fullmatch(value)
        if whole:
            return _lookup(whole.group(1), ctx)
        return _REF.sub(lambda match: str(_lookup(match.group(1), ctx)), value)
    if isinstance(value, list):
        return [resolve_refs(item, ctx) for item in value]
    if isinstance(value, dict):
        return {key: resolve_refs(item, ctx) for key, item in value.items()}
    return value


def _lookup(reference, ctx):
    head, _, rest = reference.partition(".")
    if head == "stamp":
        return ctx["stamp"]
    if head == "stamp_lower":
        return ctx["stamp"].lower()
    if head == "tenant_id":
        return ctx["tenant_id"]
    if head == "prev":
        return get_path(ctx["prev"], rest)
    if head == "invoke":
        return get_path(ctx["invoke"], rest)
    if head == "invoke_input":
        return get_path(ctx["invoke_input"], rest)
    if head == "read_back_value":
        return get_path(ctx["read_back_value"], rest)
    if head == "setup":
        index, _, path = rest.partition(".")
        return get_path(ctx["setup"][int(index)], path)
    raise KeyError(f"unknown reference ${{{reference}}}")


def _tiny_wav_base64():
    """A 0.25 s 8 kHz mono 8-bit silent WAV: a valid audio/wav a captions run can be spent on."""
    sample_rate = 8000
    samples = b"\x80" * (sample_rate // 4)
    header = b"RIFF" + struct.pack("<I", 36 + len(samples)) + b"WAVE"
    header += b"fmt " + struct.pack("<IHHIIHH", 16, 1, 1, sample_rate, sample_rate, 1, 8)
    header += b"data" + struct.pack("<I", len(samples))
    return base64.b64encode(header + samples).decode("ascii")


def _markdown_base64(text):
    return base64.b64encode(text.encode("utf-8")).decode("ascii")


def fixture(action, action_class, input, setup=(), read_back=None, cleanup=(),
            dry_run=False, residual_reason=None, note=None):
    """One probe declaration.

    `setup` / `cleanup` are sequences of (action, input) pairs; `read_back` is
    {"action", "input", "expect", ...} where expect is one of:
      absent             the read action must answer not-found (the row is gone)
      id_absent          the id must appear NOWHERE in the read payload
      id_absent_at       the id must not appear under `path` of the read payload
      field              `path` must resolve to a non-null value (or equal `equals`)
      dry_run_ack        the invoke reply must show dry_run, the approval id and a dry-run check
      invoke_output      the invoke reply must carry every one of `fields`
    """
    return {
        "action": action,
        "class": action_class,
        "setup": list(setup),
        "input": input,
        "approval": "required" if action_class == "destructive" else "none",
        "dry_run": dry_run,
        "read_back": read_back,
        "cleanup": list(cleanup),
        "residual_reason": residual_reason,
        "note": note,
    }


# ── shared setup shapes ─────────────────────────────────────────────────────────────────

def _project_setup(title, project_type_code=None):
    """A standalone project; its board and first lane are the board fixtures' anchor."""
    create = {"title": title, "description": "scratch probe fixture (#2084 P3)"}
    if project_type_code:
        create["project_type_code"] = project_type_code
    return [
        ("projects.create", create),
        ("projects.get", {"id": "${setup.0.id}"}),
        ("boards.get", {"id": "${setup.1.boards[0].id}"}),
    ]


def _card_setup(title, project_type_code=None):
    return _project_setup(title, project_type_code) + [
        ("cards.create", {
            "board_id": "${setup.1.boards[0].id}",
            "list_id": "${setup.2.lists[0].list.id}",
            "name": "scratch probe card",
            "card_type_code": "development_chore",
        }),
    ]


def _programme_setup(name):
    return [("programmes.create", {"name": name})]


def _eval_setup(name):
    return [
        ("evals.create", {"name": name, "subject_kind": "external",
                          "entry_action": "documents.get"}),
    ]


def _model_setup(title):
    return [("models.create", {"title": title, "language": "archimate",
                               "language_version": "3.2"})]


def _two_projects_setup(prefix):
    return [
        ("projects.create", {"title": f"{prefix} one",
                             "description": "scratch probe fixture (#2084 P3)"}),
        ("projects.create", {"title": f"{prefix} two",
                             "description": "scratch probe fixture (#2084 P3)"}),
    ]


def _organisation_setup(salt):
    """industry -> department -> job: the catalogue a benefit owner needs.

    The scratch tenant starts with an empty organisation catalogue; `benefits.create` refuses a
    profile without a `benefit_owner_job_id`, and a job needs an industry and a placement
    (`JobCreateIn`: industry_id, departments 1..=n with exactly one primary).  Step 0 is the
    industry, step 1 the department, step 2 the draft job — the job need not be active
    (`ensure_job_tx` only checks the row exists).  `salt` separates fixtures inside one run: the
    three keys/names are tenant-unique and the run stamp is shared.  The job key grammar is
    `^[a-z][a-z0-9_]{1,63}$`, so it uses underscores, never the stamp's hyphen form.
    """
    return [
        ("industries.create", {"key": f"probe_{salt}_${{stamp_lower}}",
                               "name": f"Scratch probe industry {salt} ${{stamp}}"}),
        ("departments.create", {"name": f"Scratch probe department {salt} ${{stamp}}",
                                "industry_id": "${setup.0.id}",
                                "ordinal": 1, "is_primary": True}),
        ("job_catalogue.create", {"job_key": f"probe_{salt}_${{stamp_lower}}",
                                  "industry_id": "${setup.0.id}",
                                  "family": "engineering",
                                  "title": f"Scratch probe benefit owner {salt} ${{stamp}}",
                                  "departments": [{"department_id": "${setup.1.id}",
                                                   "ordinal": 1,
                                                   "is_primary": True}]}),
    ]


def _benefit_profile_input(programme_index, job_index):
    """The six mandatory §8.3 fields, or the store refuses `benefit_profile_incomplete`."""
    return {
        "programme_id": f"${{setup.{programme_index}.id}}",
        "reference": "BP-${stamp}",
        "description": "scratch probe benefit",
        "baseline": {"value": 14, "measured_at": "2026-12-01"},
        "target": {"value": 8},
        "measurement_method": "scratch probe measurement, weekly",
        "benefit_owner_job_id": f"${{setup.{job_index}.id}}",
        "capabilities": ["delivery"],
        "operational_area": "delivery",
    }


# ── the fixture table — 46 destructive + 10 spend ──────────────────────────────────────

FIXTURES = [
    # ── spine: benefits ─────────────────────────────────────────────────────────────────
    fixture(
        "benefits.delete", "destructive",
        {"id": "${setup.4.id}", "_version": "${setup.4.version}"},
        setup=_organisation_setup("del") + [
            ("programmes.create", {"name": "scratch probe programme del ${stamp}"}),
            ("benefits.create", _benefit_profile_input(3, 2)),
        ],
        read_back={"action": "benefits.get", "input": {"id": "${setup.4.id}"},
                   "expect": "absent"},
        note="the organisation chain (steps 0-2) is the scratch tenant's missing catalogue; "
             "those rows are disposable residue, and the profile itself is removed and read back",
    ),
    fixture(
        "benefits.unlink", "destructive",
        {"id": "${setup.7.id}", "_version": "${setup.7.version}"},
        setup=_organisation_setup("unl") + [
            ("programmes.create", {"name": "scratch probe programme unl ${stamp}"}),
            ("benefits.create", _benefit_profile_input(3, 2)),
            # benefits.link's output_ref is a wbs_node of a project in the same programme
            # (store::spine::insert_benefit_link_tx), never a free-text label.
            ("projects.create", {"title": "scratch probe benefit project ${stamp}",
                                 "description": "scratch probe fixture (#2084 P3)",
                                 "programme_id": "${setup.3.id}"}),
            ("wbs.create", {"project_id": "${setup.5.id}", "kind": "deliverable",
                            "title": "scratch probe benefit output"}),
            ("benefits.link", {"programme_id": "${setup.3.id}",
                               "benefit_id": "${setup.4.id}",
                               "output_ref": "${setup.6.id}",
                               "capability_ref": "probe-capability",
                               "operational_outcome": "probe-outcome",
                               "strategic_objective": "probe-objective"}),
        ],
        read_back={"action": "benefits.link_list", "input": {"programme_id": "${setup.3.id}"},
                   "expect": "id_absent", "id": "${setup.7.id}"},
        note="the organisation chain and the project/wbs node are prerequisites; the benefit "
             "edge is the row removed and read back",
    ),
    fixture(
        "cadences.delete", "destructive",
        {"id": "${setup.1.id}", "_version": "${setup.1.version}"},
        setup=_programme_setup("scratch probe programme cad ${stamp}") + [
            ("cadences.create", {"programme_id": "${setup.0.id}",
                                 "kind": "sprint", "period": "SP-${stamp}"}),
        ],
        read_back={"action": "cadences.list", "input": {"programme_id": "${setup.0.id}"},
                   "expect": "id_absent", "id": "${setup.1.id}"},
    ),
    fixture(
        "project_dependencies.delete", "destructive",
        {"id": "${setup.2.id}"},
        setup=_two_projects_setup("scratch probe dependency ${stamp}") + [
            ("project_dependencies.create", {"from_project": "${setup.0.id}",
                                             "to_project": "${setup.1.id}",
                                             "kind": "blocks"}),
        ],
        read_back={"action": "project_dependencies.list", "input": {"project_id": "${setup.0.id}"},
                   "expect": "id_absent", "id": "${setup.2.id}"},
    ),
    fixture(
        "registers.delete", "destructive",
        {"id": "${setup.1.id}", "_version": "${setup.1.version}"},
        setup=[("projects.create", {"title": "scratch probe register ${stamp}",
                                    "description": "scratch probe fixture (#2084 P3)"}),
               ("registers.create", {"project_id": "${setup.0.id}", "kind": "assumption",
                                     "title": "scratch probe assumption"})],
        read_back={"action": "registers.get", "input": {"id": "${setup.1.id}"},
                   "expect": "absent"},
    ),
    fixture(
        "stakeholders.delete", "destructive",
        {"id": "${setup.1.id}", "_version": "${setup.1.version}"},
        setup=[("projects.create", {"title": "scratch probe stakeholder ${stamp}",
                                    "description": "scratch probe fixture (#2084 P3)"}),
               ("stakeholders.create", {"project_id": "${setup.0.id}",
                                        "name": "scratch probe stakeholder"})],
        read_back={"action": "stakeholders.get", "input": {"id": "${setup.1.id}"},
                   "expect": "absent"},
    ),
    fixture(
        "stakeholders.profile_delete", "destructive",
        {"id": "${setup.1.id}", "_version": "${setup.1.version}"},
        setup=_programme_setup("scratch probe programme prof ${stamp}") + [
            ("stakeholders.profile_create", {"programme_id": "${setup.0.id}",
                                             "name": "scratch probe profile"}),
        ],
        read_back={"action": "stakeholders.profile_list",
                   "input": {"programme_id": "${setup.0.id}"},
                   "expect": "id_absent", "id": "${setup.1.id}"},
    ),
    fixture(
        "tranches.delete", "destructive",
        {"id": "${setup.1.id}", "_version": "${setup.1.version}"},
        setup=_programme_setup("scratch probe programme trn ${stamp}") + [
            ("tranches.create", {"programme_id": "${setup.0.id}", "number": 1,
                                 "name": "scratch probe tranche"}),
        ],
        read_back={"action": "tranches.list", "input": {"programme_id": "${setup.0.id}"},
                   "expect": "id_absent", "id": "${setup.1.id}"},
    ),
    fixture(
        "wbs.delete", "destructive",
        {"id": "${setup.1.id}", "_version": "${setup.1.version}"},
        setup=[("projects.create", {"title": "scratch probe wbs ${stamp}",
                                    "description": "scratch probe fixture (#2084 P3)"}),
               ("wbs.create", {"project_id": "${setup.0.id}", "kind": "deliverable",
                               "title": "scratch probe deliverable"})],
        read_back={"action": "wbs.get", "input": {"id": "${setup.1.id}"},
                   "expect": "absent"},
    ),

    # ── board family ────────────────────────────────────────────────────────────────────
    fixture(
        "cards.archive", "destructive",
        {"id": "${setup.3.id}", "_version": "${setup.3.version}"},
        setup=_card_setup("scratch probe archive ${stamp}", project_type_code="it"),
        read_back={"action": "cards.get", "input": {"id": "${setup.3.id}"},
                   "expect": "field", "path": "card.archived_at", "not_null": True},
        cleanup=[("cards.unarchive", {"id": "${setup.3.id}",
                                        "_version": "${read_back_value.card.version}"})],
    ),
    fixture(
        "comments.delete", "destructive",
        {"id": "${setup.4.id}", "_version": "${setup.4.version}"},
        setup=_card_setup("scratch probe comment ${stamp}") + [
            ("cards.comment", {"id": "${setup.3.id}", "body": "scratch probe comment"}),
        ],
        read_back={"action": "cards.get", "input": {"id": "${setup.3.id}"},
                   "expect": "id_absent", "id": "${setup.4.id}"},
    ),
    fixture(
        "custom_fields.clear_value", "destructive",
        {"card_id": "${setup.3.id}", "custom_field_id": "${setup.4.id}"},
        setup=_card_setup("scratch probe clear ${stamp}") + [
            ("custom_fields.create", {"board_id": "${setup.1.boards[0].id}",
                                      "name": "scratch probe field", "kind": "text"}),
            ("custom_fields.set_value", {"card_id": "${setup.3.id}",
                                         "custom_field_id": "${setup.4.id}",
                                         "content": "probe"}),
        ],
        read_back={"action": "cards.get", "input": {"id": "${setup.3.id}"},
                   "expect": "id_absent_at", "path": "custom_field_values",
                   "id": "${setup.4.id}"},
    ),
    fixture(
        "custom_fields.delete", "destructive",
        {"id": "${setup.4.id}", "_version": "${setup.4.version}"},
        setup=_card_setup("scratch probe field ${stamp}") + [
            ("custom_fields.create", {"board_id": "${setup.1.boards[0].id}",
                                      "name": "scratch probe field", "kind": "text"}),
        ],
        read_back={"action": "boards.get", "input": {"id": "${setup.1.boards[0].id}"},
                   "expect": "id_absent", "id": "${setup.4.id}"},
    ),
    fixture(
        "labels.delete", "destructive",
        {"id": "${setup.3.id}", "_version": "${setup.3.version}"},
        setup=_project_setup("scratch probe label ${stamp}") + [
            ("labels.create", {"board_id": "${setup.1.boards[0].id}",
                               "name": "scratch probe label", "color": "#123456"}),
        ],
        read_back={"action": "boards.get", "input": {"id": "${setup.1.boards[0].id}"},
                   "expect": "id_absent", "id": "${setup.3.id}"},
    ),
    fixture(
        "task_lists.delete", "destructive",
        {"id": "${setup.4.id}", "_version": "${setup.4.version}"},
        setup=_card_setup("scratch probe checklist ${stamp}") + [
            ("task_lists.create", {"card_id": "${setup.3.id}",
                                   "name": "scratch probe checklist"}),
        ],
        read_back={"action": "cards.get", "input": {"id": "${setup.3.id}"},
                   "expect": "id_absent", "id": "${setup.4.id}"},
    ),
    fixture(
        "tasks.delete", "destructive",
        {"id": "${setup.5.id}", "_version": "${setup.5.version}"},
        setup=_card_setup("scratch probe task ${stamp}") + [
            ("task_lists.create", {"card_id": "${setup.3.id}",
                                   "name": "scratch probe checklist"}),
            ("tasks.create", {"task_list_id": "${setup.4.id}",
                              "name": "scratch probe task"}),
        ],
        read_back={"action": "cards.get", "input": {"id": "${setup.3.id}"},
                   "expect": "id_absent", "id": "${setup.5.id}"},
    ),
    fixture(
        "webhooks.delete", "destructive",
        {"id": "00000000-0000-0000-0000-000000000000"},
        residual_reason=(
            "the read-back is not implemented: no served action lists webhooks (the only read "
            "is the board HTTP route, crates/api/src/board.rs list_webhooks_tx); the pod CLI "
            "serves actions only, so a delete could not be observed"
        ),
    ),

    # ── channels ───────────────────────────────────────────────────────────────────────
    fixture(
        "channels.unbind", "destructive",
        {"tenant_id": "${tenant_id}", "channel_kind": "web",
         "route_key": "scratch-probe-${stamp}"},
        setup=[("channels.bind", {"tenant_id": "${tenant_id}", "channel_kind": "web",
                                  "route_key": "scratch-probe-${stamp}", "config": {}})],
        read_back={"action": "channels.list", "input": {},
                   "expect": "id_absent", "id": "${setup.0.id}"},
    ),

    # ── documents, repositories, secrets ───────────────────────────────────────────────
    fixture(
        "documents.delete", "destructive",
        {"id": "${setup.0.id}", "_version": "${setup.0.version}"},
        setup=[("documents.create", {"title": "scratch probe document ${stamp}",
                                     "content_type": "text/markdown",
                                     "content_base64": _markdown_base64(
                                         "scratch probe document (#2084 P3)\n")})],
        read_back={"action": "documents.get", "input": {"id": "${setup.0.id}"},
                   "expect": "field", "path": "status", "equals": "deleted"},
    ),
    fixture(
        "repositories.delete", "destructive",
        {"id": "${setup.0.id}", "_version": "${setup.0.version}"},
        setup=[("repositories.create",
                {"url": "https://example.invalid/scratch-probe-${stamp}.git"})],
        read_back={"action": "repositories.get", "input": {"id": "${setup.0.id}"},
                   "expect": "absent"},
    ),
    fixture(
        "repositories.unlink", "destructive",
        {"project_id": "${setup.1.id}", "repository_id": "${setup.0.id}"},
        residual_reason=(
            "the read-back is not implemented: no served action lists a repository's project "
            "links (repositories.get returns the repository, repositories.list returns rows); "
            "the unlink would be unobservable through the pod CLI"
        ),
    ),
    fixture(
        "secrets.delete", "destructive",
        {"id": "${setup.0.id}", "_version": "${setup.0.version}"},
        setup=[("secrets.create", {"name": "scratch-probe-del-${stamp}",
                                   "value": "probe-value"})],
        read_back={"action": "secrets.get", "input": {"id": "${setup.0.id}"},
                   "expect": "absent"},
    ),
    fixture(
        "secrets.rotate", "destructive",
        {"id": "${setup.0.id}", "_version": "${setup.0.version}",
         "value": "probe-rotated"},
        setup=[("secrets.create", {"name": "scratch-probe-rot-${stamp}",
                                   "value": "probe-value"})],
        read_back={"action": "secrets.get", "input": {"id": "${setup.0.id}"},
                   "expect": "field", "path": "version", "equals": 2},
        cleanup=[("secrets.rotate", {"id": "${setup.0.id}",
                                      "_version": "${read_back_value.version}",
                                      "value": "probe-value"})],
    ),

    # ── eval family ────────────────────────────────────────────────────────────────────
    fixture(
        "evals.retire", "destructive",
        {"id": "${setup.0.id}"},
        setup=_eval_setup("scratch probe eval ${stamp}"),
        read_back={"action": "evals.get", "input": {"id": "${setup.0.id}"},
                   "expect": "field", "path": "status", "equals": "retired"},
    ),
    fixture(
        "eval_cases.delete", "destructive",
        {"version_id": "${setup.1.id}", "id": "${setup.2.id}"},
        setup=_eval_setup("scratch probe eval ${stamp}") + [
            ("eval_versions.create", {"eval_id": "${setup.0.id}"}),
            ("eval_cases.create", {"version_id": "${setup.1.id}",
                                   "input": "scratch probe case"}),
        ],
        read_back={"action": "eval_cases.list", "input": {"version_id": "${setup.1.id}"},
                   "expect": "id_absent", "id": "${setup.2.id}"},
    ),
    fixture(
        "eval_metrics.delete", "destructive",
        {"version_id": "${setup.1.id}", "id": "${setup.2.id}"},
        setup=_eval_setup("scratch probe eval ${stamp}") + [
            ("eval_versions.create", {"eval_id": "${setup.0.id}"}),
            ("eval_metrics.create", {"version_id": "${setup.1.id}",
                                     "key": "probe_metric", "role": "quality",
                                     "kind": "binary", "label": "probe",
                                     "grader_kind": "none"}),
        ],
        read_back={"action": "eval_versions.get", "input": {"id": "${setup.1.id}"},
                   "expect": "id_absent", "id": "${setup.2.id}"},
    ),

    # ── models ─────────────────────────────────────────────────────────────────────────
    fixture(
        "models.delete", "destructive",
        {"id": "${setup.0.id}", "_version": "${setup.0.version}"},
        setup=_model_setup("scratch probe model ${stamp}"),
        read_back={"action": "models.get", "input": {"id": "${setup.0.id}"},
                   "expect": "absent"},
    ),
    fixture(
        "model_elements.delete", "destructive",
        {"id": "${setup.1.id}", "_version": "${setup.1.version}"},
        setup=_model_setup("scratch probe model ${stamp}") + [
            ("model_elements.create", {"model_id": "${setup.0.id}",
                                       "kind": "application_component",
                                       "name": "scratch probe component"}),
        ],
        read_back={"action": "model_elements.list", "input": {"model_id": "${setup.0.id}"},
                   "expect": "id_absent", "id": "${setup.1.id}"},
    ),
    fixture(
        "model_relationships.delete", "destructive",
        {"id": "${setup.3.id}", "_version": "${setup.3.version}"},
        setup=_model_setup("scratch probe model ${stamp}") + [
            ("model_elements.create", {"model_id": "${setup.0.id}",
                                       "kind": "application_component",
                                       "name": "scratch probe source"}),
            ("model_elements.create", {"model_id": "${setup.0.id}",
                                       "kind": "application_component",
                                       "name": "scratch probe target"}),
            ("model_relationships.create", {"model_id": "${setup.0.id}",
                                            "kind": "serving",
                                            "source_id": "${setup.1.id}",
                                            "target_id": "${setup.2.id}"}),
        ],
        read_back={"action": "model_relationships.list",
                   "input": {"model_id": "${setup.0.id}"},
                   "expect": "id_absent", "id": "${setup.3.id}"},
    ),
    fixture(
        "model_views.delete", "destructive",
        {"id": "${setup.1.id}", "_version": "${setup.1.version}"},
        setup=_model_setup("scratch probe model ${stamp}") + [
            ("model_views.create", {"model_id": "${setup.0.id}",
                                    "name": "scratch probe view"}),
        ],
        read_back={"action": "model_views.list", "input": {"model_id": "${setup.0.id}"},
                   "expect": "id_absent", "id": "${setup.1.id}"},
    ),
    fixture(
        "view_objects.delete", "destructive",
        {"id": "00000000-0000-0000-0000-000000000000"},
        residual_reason=(
            "the read-back is not implemented: no served action lists a view's objects "
            "(view_objects has create/update/delete only); models.render emits an SVG, not a "
            "row listing, so a delete could not be observed directly"
        ),
    ),
    fixture(
        "view_connections.delete", "destructive",
        {"id": "00000000-0000-0000-0000-000000000000"},
        residual_reason=(
            "the read-back is not implemented: no served action lists a view's connectors "
            "(view_connections has create/update/delete only), so a delete could not be "
            "observed directly"
        ),
    ),

    # ── architecture ───────────────────────────────────────────────────────────────────
    fixture(
        "architecture.artifacts_delete", "destructive",
        {"id": "${setup.2.id}", "_version": "${setup.2.version}"},
        setup=[("projects.create", {"title": "scratch probe artifact ${stamp}",
                                    "description": "scratch probe fixture (#2084 P3)"}),
               ("architecture.types_create", {"key": "probe_arch_${stamp_lower}",
                                              "name": "scratch probe artefact type ${stamp}",
                                              "artifact_kind": "catalog",
                                              "phase_code": "preliminary",
                                              "plateau": "psa"}),
               ("architecture.artifacts_create",
                {"project_id": "${setup.0.id}",
                 "artifact_type_id": "${setup.1.id}",
                 "phase_code": "preliminary",
                 "plateau": "psa",
                 "artifact_kind": "catalog",
                 "title": "scratch probe artefact ${stamp}"})],
        read_back={"action": "architecture.artifacts_get",
                   "input": {"id": "${setup.2.id}"}, "expect": "absent"},
        note="the project and custom artefact type are prerequisites (types_create seeds the "
             "tenant standard); the artefact row is hard-deleted and read back as not-found",
    ),

    # ── projects ───────────────────────────────────────────────────────────────────────
    fixture(
        "projects.deliverable_delete", "destructive",
        {"id": "${setup.1.id}", "_version": "${setup.1.version}"},
        setup=[("projects.create", {"title": "scratch probe deliverable ${stamp}",
                                    "description": "scratch probe fixture (#2084 P3)"}),
               ("projects.deliverable_create",
                {"project_id": "${setup.0.id}",
                 "name": "scratch probe deliverable ${stamp}",
                 "kind": "document",
                 "description": "scratch probe deliverable"})],
        read_back={"action": "projects.deliverable_get",
                   "input": {"id": "${setup.1.id}"}, "expect": "absent"},
    ),
    fixture(
        "projects.close", "destructive",
        {"id": "${setup.0.id}", "reason": "scratch probe close"},
        setup=[("projects.create", {"title": "scratch probe close ${stamp}",
                                    "description": "scratch probe fixture (#2084 P3)"})],
        read_back={"action": "projects.get", "input": {"id": "${setup.0.id}"},
                   "expect": "field", "path": "project.status", "equals": "closed"},
        note=("no cleanup: projects.reopen admits only a closed project whose meta.viability is "
              "'rework' (projects.rs projects_reopen); the closed scratch project is left as "
              "the probe's disposable output"),
    ),
    fixture(
        "pm.close", "destructive",
        {"job_binding_id": "00000000-0000-0000-0000-000000000000",
         "project_id": "00000000-0000-0000-0000-000000000000",
         "closure": "scratch probe closure"},
        residual_reason=(
            "the prerequisite the scratch tenant lacks: pm.close asserts an ACTIVE job binding "
            "whose job_key is the PM job (pm/mod.rs assert_pm) and no served action mints a job "
            "binding, so the call cannot pass its first assertion"
        ),
    ),

    # ── prompt recipes ────────────────────────────────────────────────────────────────
    fixture(
        "prompt_recipes.discard", "destructive",
        {"key": "probe_discard_${stamp_lower}", "version": 1},
        setup=[("prompt_recipes.create", {
            "key": "probe_discard_${stamp_lower}",
            "title": "scratch probe prompt ${stamp}",
            "sections": [{"position": 1, "source_kind": "system", "required": True,
                          "template": "Scratch probe prompt."}],
        })],
        read_back={"action": "prompt_recipes.get",
                   "input": {"key": "probe_discard_${stamp_lower}", "version": 1},
                   "expect": "absent"},
    ),

    # ── authority: the tenant kill switch and autonomy ceilings ───────────────────────
    fixture(
        "authority.halt_set", "destructive",
        {"halted": True, "reason": "scratch probe halt"},
        residual_reason=(
            "the prerequisite the scratch tenant lacks: the handler is admin-only "
            "(crates/actions/src/authority.rs authority_halt_set refuses any ctx.role != "
            "Role::Admin with 403 admin_required), while the operator path the probe uses "
            "always invokes as Role::KataExecutor (apps/server/src/admin/action.rs "
            "ActionCaller::call_gated; main.rs ActionCommand::Invoke calls new_as), so no "
            "pod-CLI call from the scratch tenant can clear the admin check"
        ),
    ),
    fixture(
        "authority.autonomy_set", "destructive",
        {"scope_kind": "project",
         "scope_id": "00000000-0000-0000-0000-000000000000",
         "ceiling": "assist"},
        residual_reason=(
            "the prerequisite the scratch tenant lacks: the handler is admin-only "
            "(crates/actions/src/authority.rs authority_autonomy_set refuses any ctx.role != "
            "Role::Admin with 403 admin_required), while the operator path the probe uses "
            "always invokes as Role::KataExecutor (apps/server/src/admin/action.rs "
            "ActionCaller::call_gated; main.rs ActionCommand::Invoke calls new_as), so no "
            "pod-CLI call from the scratch tenant can clear the admin check"
        ),
    ),

    # ── governance ────────────────────────────────────────────────────────────────────
    fixture(
        "trace_links.delete", "destructive",
        {"id": "${setup.2.id}"},
        setup=_two_projects_setup("scratch probe trace ${stamp}") + [
            ("trace_links.create", {"from_type": "project", "from_id": "${setup.0.id}",
                                    "to_type": "project", "to_id": "${setup.1.id}",
                                    "kind": "traces"}),
        ],
        read_back={"action": "trace_links.list",
                   "input": {"from_type": "project", "from_id": "${setup.0.id}"},
                   "expect": "id_absent", "id": "${setup.2.id}"},
    ),

    # ── ops: the six dry-run-capable destructive verbs ────────────────────────────────
    fixture(
        "ops.k8s_restart", "destructive",
        {"namespace": "conveyor", "deployment": "conveyor", "dry_run": True},
        dry_run=True,
        read_back={"expect": "dry_run_ack"},
        note="dry run only: ops/writes.rs returns the request body and calls no cluster client",
    ),
    fixture(
        "ops.k8s_scale", "destructive",
        {"namespace": "conveyor", "deployment": "conveyor", "replicas": 3, "dry_run": True},
        dry_run=True,
        read_back={"expect": "dry_run_ack"},
        note="dry run only: no cluster write and no cluster call",
    ),
    fixture(
        "ops.k8s_rollback", "destructive",
        {"namespace": "conveyor", "deployment": "conveyor", "dry_run": True},
        dry_run=True,
        residual_reason=(
            "the prerequisite the scratch tenant lacks: even the dry-run path calls "
            "read_deployment (ops/writes.rs: current revision, the ReplicaSet and its template) "
            "before it short-circuits, and the serve pod carries no service-account token by "
            "design (ops/mod.rs: conveyor-worker is the only pod that automounts one) — measured "
            "503 action-service-unconfigured from the operator CLI"
        ),
    ),
    fixture(
        "ops.k8s_flag_flip", "destructive",
        {"namespace": "conveyor", "deployment": "conveyor", "flag": "SCRATCH_PROBE",
         "value": "off", "dry_run": True},
        dry_run=True,
        residual_reason=(
            "the prerequisite the scratch tenant lacks: even the dry-run path must assert the "
            "flag is not already on the observed Deployment, so it calls read_deployment "
            "(a cluster READ) before it short-circuits; the serve pod carries no "
            "service-account token by design (ops/mod.rs: conveyor-worker is the only pod that "
            "automounts one) — measured 503 action-service-unconfigured from the operator CLI"
        ),
    ),
    fixture(
        "ops.host_restart_unit", "destructive",
        {"host": "scratch-probe", "unit": "com.nonagentic.conveyor-probe", "dry_run": True},
        dry_run=True,
        residual_reason=(
            "the prerequisite the scratch tenant lacks: even the dry-run path reads the "
            "tenant's ops host registry (ops/host.rs registered + allowlisted) before it "
            "short-circuits, and the scratch tenant registers no host"
        ),
    ),
    fixture(
        "ops.mitigate", "destructive",
        {"incident_id": "00000000-0000-0000-0000-000000000000",
         "action": "none", "input": {}, "no_action_required": True,
         "reason": "scratch probe"},
        residual_reason=(
            "the prerequisite the scratch tenant lacks: a mitigation follows ops.triage on an "
            "incident card, and triage names a published runbook procedure the scratch tenant "
            "does not have; the wrapper also refuses a dry_run input (ops/incidents.rs: 'a "
            "mitigation executes the write; dry-run the verb instead'), so the inner verb's "
            "dry run cannot stand in"
        ),
    ),

    # ── spend: five direct model-host calls (residual) ────────────────────────────────
    fixture(
        "media.generate_image", "spend",
        {"prompt": "scratch probe image"},
        residual_reason=(
            "no executor is configured for the kind: media.generate_image is served directly "
            "by the external image host with no dry run (media.rs DIRECT_KINDS), so the probe "
            "cannot exercise it without spending on a host the run may not reach"
        ),
    ),
    fixture(
        "media.generate_svg", "spend",
        {"document": "00000000-0000-0000-0000-000000000000"},
        residual_reason=(
            "no executor is configured for the kind: media.generate_svg is served directly by "
            "the SVG host with no dry run (media.rs DIRECT_KINDS); it spends on an external "
            "model host"
        ),
    ),
    fixture(
        "media.generate_video", "spend",
        {"prompt": "scratch probe video"},
        residual_reason=(
            "no executor is configured for the kind: media.generate_video is served directly "
            "by the video provider with no dry run (media.rs DIRECT_KINDS); it submits, polls "
            "and stores on an external host at the tenant's cost"
        ),
    ),
    fixture(
        "media.transcribe", "spend",
        {"document": "00000000-0000-0000-0000-000000000000"},
        residual_reason=(
            "no executor is configured for the kind: media.transcribe is served directly by "
            "the ASR host with no dry run (media.rs DIRECT_KINDS)"
        ),
    ),
    fixture(
        "produce.speech", "spend",
        {"text": "scratch probe speech"},
        residual_reason=(
            "no executor is configured for the kind: produce.speech is served directly by the "
            "speech host with no dry run (integrations/audio.rs), so it cannot be exercised "
            "without spending on an external host"
        ),
    ),

    # ── spend: five internal executions, each blocked by a measured tenant credential ───
    fixture(
        "media.captions", "spend",
        {"document": "${setup.0.id}",
         "shots": [{"index": 0, "duration_ms": 250}],
         "format": "srt"},
        residual_reason=(
            "the prerequisite the scratch tenant lacks: media.captions opens the tenant's "
            "sealed `licence.token` for the ASR service (crates/actions/src/captions.rs) and "
            "refuses 503 `action-service-unlicensed` when it is absent — measured \"tenant "
            "01a26140-c077-7792-9a9f-5e71bf388c6a has no sealed licence.token; the "
            "licence-gated service refuses an unauthenticated call, so nothing was sent\"; a "
            "scratch tenant has no licence to mint"
        ),
    ),
    fixture(
        "produce.brief", "spend",
        {"topic": "a scratch probe topic for #2084", "model": "gemma"},
        residual_reason=(
            "the prerequisite the scratch tenant lacks: produce.brief's model leg "
            "(produce/compose.rs ask) sends the tenant's sealed `llm_medium.token` when present "
            "and is anonymous otherwise; the router refuses an anonymous chat call — measured "
            "502 \"inference answered 401\" with an explicit model (without one it answers "
            "422 on the null model). The scratch tenant holds no llm_medium.token to seal"
        ),
    ),
    fixture(
        "produce.script", "spend",
        {"brief": "a scratch probe brief for #2084", "target_duration_ms": 4000,
         "model": "gemma"},
        residual_reason=(
            "the prerequisite the scratch tenant lacks: produce.script's model leg "
            "(produce/compose.rs ask) needs the tenant's sealed `llm_medium.token`; without it "
            "the router refuses the anonymous call — measured 502 \"inference answered 401\""
        ),
    ),
    fixture(
        "produce.storyboard", "spend",
        {"brief": "a scratch probe storyboard for #2084", "model": "gemma",
         "shots": [{"id": "s1", "description": "a probe frame", "duration_ms": 1000}]},
        residual_reason=(
            "the prerequisite the scratch tenant lacks: produce.storyboard's model leg "
            "(produce/compose.rs ask) needs the tenant's sealed `llm_medium.token`; without it "
            "the router refuses the anonymous call — measured 502 \"inference answered 401\""
        ),
    ),
    fixture(
        "produce.redesign", "spend",
        {"document_id": "${setup.0.id}",
         "brief": "a scratch probe redesign for #2084", "model": "gemma"},
        residual_reason=(
            "the prerequisite the scratch tenant lacks: produce.redesign's model leg "
            "(produce/compose.rs ask) needs the tenant's sealed `llm_medium.token`; without it "
            "the router refuses the anonymous call — measured 502 \"inference answered 401\""
        ),
    ),
]

# ── the tenant guard ────────────────────────────────────────────────────────────────────


class GuardRefusal(Exception):
    """The probe refused to run: the tenant is not the scratch tenant."""


def assert_scratch_tenant(tenant):
    """Refuse the programme tenant and every slug that is not the scratch tenant."""
    slug = (tenant or "").strip()
    if slug.lower() == PROGRAMME_TENANT:
        raise GuardRefusal(
            f"refused: {tenant!r} is the programme tenant; no probe may write to it")
    if slug != SCRATCH_TENANT:
        raise GuardRefusal(
            f"refused: {tenant!r} is not the scratch tenant {SCRATCH_TENANT!r}; "
            "the probe writes nowhere else")
    return slug


def scratch_session(tenant, transport_factory):
    """Guard first, transport second: a refusal builds no transport and invokes nothing."""
    assert_scratch_tenant(tenant)
    return transport_factory()


# ── the transport ──────────────────────────────────────────────────────────────────────


def is_log_record(value):
    return isinstance(value, dict) and all(
        key in value for key in ("timestamp", "level", "fields"))


def parse_action_output(output):
    """The action's JSON from output that may carry single-line log records."""
    decoder = json.JSONDecoder()
    stripped = output.strip()
    if stripped:
        try:
            value = json.loads(stripped)
        except ValueError:
            pass
        else:
            if not is_log_record(value):
                return value
    offset = 0
    for line in output.splitlines(keepends=True):
        content = line.lstrip()
        if content[:1] in ("{", "["):
            start = offset + (len(line) - len(content))
            try:
                value, _ = decoder.raw_decode(output, start)
            except ValueError:
                pass
            else:
                if not is_log_record(value):
                    return value
        offset += len(line)
    raise ValueError("no action JSON in transport output")


def _argv(tenant, action, approval_id=None, actor_id=None):
    args = ["admin", "action", "invoke", "--tenant", tenant, "--name", action,
            "--input", "/dev/stdin"]
    if approval_id:
        args += ["--approval-id", approval_id]
    if actor_id:
        args += ["--actor-id", actor_id]
    return ["conveyor"] + args


class ShellTransport:
    """The operator path: the pod CLI over ssh (the programme-record.py shape)."""

    def __init__(self, tenant):
        self.tenant = tenant
        self.sent = []

    def command(self, action, approval_id=None, actor_id=None):
        key = os.environ.get("CONVEYOR_SSH_KEY")
        host = os.environ.get("CONVEYOR_HOST")
        if not key:
            raise SystemExit("FAILED: CONVEYOR_SSH_KEY is required for the real transport")
        if not host:
            raise SystemExit("FAILED: CONVEYOR_HOST is required for the real transport")
        namespace = os.environ.get("CONVEYOR_NAMESPACE") or DEFAULT_NAMESPACE
        deploy = os.environ.get("CONVEYOR_DEPLOY") or DEFAULT_DEPLOY
        container = os.environ.get("CONVEYOR_CONTAINER") or DEFAULT_CONTAINER
        return ["ssh", "-i", key, "-o", "ConnectTimeout=10", host,
                "sudo", "KUBECONFIG=/etc/rancher/k3s/k3s.yaml",
                "kubectl", "-n", namespace, "exec", "-i", "-c", container, deploy, "--"] + \
            _argv(self.tenant, action, approval_id=approval_id, actor_id=actor_id)

    def call(self, action, payload, approval_id=None, actor_id=None):
        stdin = json.dumps(payload, separators=(",", ":")) + "\n"
        if isinstance(payload, dict) and "input" in payload:
            # The admin CLI unwraps a top-level "input" as its envelope; approvals.request
            # carries that key itself, so the document must be wrapped one level.
            stdin = json.dumps({"input": payload}, separators=(",", ":")) + "\n"
        command = self.command(action, approval_id=approval_id, actor_id=actor_id)
        self.sent.append({"action": action, "payload": payload,
                          "approval_id": approval_id, "actor_id": actor_id})
        try:
            completed = subprocess.run(command, input=stdin, capture_output=True,
                                       text=True, encoding="utf-8", errors="replace")
        except OSError as error:
            return {"ok": False, "value": None, "error": f"transport: {error}"}
        if completed.returncode != 0:
            detail = (completed.stderr or "") + (completed.stdout or "")
            return {"ok": False, "value": None,
                    "error": detail.strip()[:4000] or f"exit {completed.returncode}"}
        try:
            return {"ok": True, "value": parse_action_output(completed.stdout), "error": None}
        except ValueError:
            return {"ok": False, "value": None,
                    "error": f"output is not JSON: {completed.stdout[:500]!r}"}


class StubTransport:
    """Offline transport for --self-test: canned replies, every call recorded."""

    def __init__(self, replies):
        self.replies = replies
        self.calls = []

    def call(self, action, payload, approval_id=None, actor_id=None):
        self.calls.append({"action": action, "payload": payload,
                           "approval_id": approval_id, "actor_id": actor_id})
        reply = self.replies.get(action)
        if reply is None:
            return {"ok": False, "value": None, "error": f"stub has no reply for {action}"}
        if isinstance(reply, Exception):
            raise reply
        return reply


# ── the approval flow ──────────────────────────────────────────────────────────────────


def request_and_decide(transport, action, invoke_input, ctx, step):
    """approvals.request (gate = the action) then approvals.decide; returns (id, records).

    Two tenant facts this build measures shape the payloads:

    * a gate over a destructive action always names evidence (`Effect::Destructive` makes the
      list mandatory); the probe's evidence is its read-back, so it opens the gate with the
      explicit `evidence_waiver_reason` the writer stores under `meta.evidence_waiver`;
    * the scratch tenant's policies are `approver_kind = rule`, and the operator CLI is a
      service principal.  The decision writer refuses a non-human decision on a rule gate unless
      the decision names a published `category = decision` document, so the decide carries the
      run's `delegation_ref` (see `ensure_delegation`).  Two distinct active member ids are still
      what clears `requester_cannot_decide`.
    """
    request = {
        "gate": action,
        "kind": "gate",
        "action": action,
        "input": invoke_input,
        "proposed_input": invoke_input,
        "description": f"scratch probe for conveyor#2084: {action} {ctx['stamp']}",
        "evidence_waiver_reason": (
            "scratch-tenant probe for conveyor#2084: the fixture is disposable and the "
            "read-back is the evidence"),
    }
    asked = transport.call("approvals.request", request,
                           actor_id=ctx.get("request_actor"))
    step["approval_request"] = asked
    if not asked["ok"]:
        return None
    approval_id = asked["value"].get("id") if isinstance(asked["value"], dict) else None
    if not approval_id:
        step["approval_decide_error"] = "approvals.request returned no id"
        return None
    decide_input = {"approval_id": approval_id, "decision": "approve",
                    "note": f"scratch probe for conveyor#2084 ({ctx['stamp']})"}
    if ctx.get("delegation_ref"):
        decide_input["delegation_ref"] = ctx["delegation_ref"]
    decided = transport.call(
        "approvals.decide", decide_input, actor_id=ctx.get("decide_actor"))
    step["approval_decide"] = decided
    if not decided["ok"]:
        return None
    return approval_id


def _delegation_markdown(stamp):
    """The published decision document that authorises a rule-kind decision."""
    return (
        "# Scratch tenant rule delegation (conveyor#2084)\n\n"
        "## Context\n\n"
        "The scratch tenant's gate policies are approver_kind=rule, q=1, self_approval "
        "forbidden. The operator CLI acts as a service principal, which the decision writer "
        "refuses on a rule-approver gate unless the decision names a published delegation "
        "document.\n\n"
        "## Decision\n\n"
        "Every scratch-probe decision of the run stamped " + stamp + " is made under this "
        "delegation, by an active member distinct from the requester.\n\n"
        "## Consequences\n\n"
        "The audit records decided_by_kind=rule with this document as the delegation "
        "reference. The document remains in the scratch tenant as standing probe evidence.\n\n"
        "## Evidence\n\n"
        "docs/evidence/scratch-probes/" + stamp + "/ in the conveyor repository.\n"
    )


def ensure_delegation(transport, ctx):
    """Create and publish the run's delegation document; returns (id, records)."""
    stamp = ctx["stamp"]
    created = transport.call("documents.create", {
        "title": f"Scratch tenant rule delegation (conveyor#2084) {stamp}",
        "content_type": "text/markdown",
        "content_base64": _markdown_base64(_delegation_markdown(stamp)),
        "category": "decision",
        "meta": {"probe": "conveyor#2084", "stamp": stamp},
    })
    records = {"create": created}
    if not created["ok"] or not isinstance(created["value"], dict):
        return None, records
    document_id = created["value"].get("id")
    version = created["value"].get("version")
    if not document_id:
        return None, records
    published = transport.call("documents.publish",
                               {"id": document_id, "publish": True, "_version": version})
    records["publish"] = published
    if not published["ok"]:
        return None, records
    records["document_id"] = document_id
    return document_id, records


# ── read-back evaluation ──────────────────────────────────────────────────────────────


def contains_id(value, needle):
    if isinstance(value, str):
        return value == needle
    if isinstance(value, list):
        return any(contains_id(item, needle) for item in value)
    if isinstance(value, dict):
        return any(contains_id(item, needle) for item in value.values())
    return False


def evaluate_read_back(read_back, ctx, invoke, approval_id):
    """Return {"observed":..., "proven": bool, "detail": str} for one read-back spec."""
    expect = read_back["expect"]
    if expect == "dry_run_ack":
        if not invoke["ok"] or not isinstance(invoke["value"], dict):
            return {"observed": None, "proven": False,
                    "detail": f"invoke did not succeed: {invoke.get('error')}"}
        value = invoke["value"]
        checks = [check for check in (value.get("checks") or [])
                  if isinstance(check, dict) and check.get("name") == "dry_run"]
        observed = {"dry_run": value.get("dry_run"),
                    "approval_id": value.get("approval_id"),
                    "target": value.get("target"),
                    "checks": value.get("checks")}
        proven = (value.get("dry_run") is True
                  and str(value.get("approval_id")) == str(approval_id)
                  and bool(checks) and all(check.get("ok") is True for check in checks))
        return {"observed": observed, "proven": proven,
                "detail": "dry-run reply carries dry_run, the approval id and a dry_run check"
                if proven else "the dry-run reply does not bind the approval and the dry run"}

    if expect == "invoke_output":
        if not invoke["ok"] or not isinstance(invoke["value"], dict):
            return {"observed": None, "proven": False,
                    "detail": f"invoke did not succeed: {invoke.get('error')}"}
        missing = [field for field in read_back.get("fields", [])
                   if read_back.get("fields") and field not in invoke["value"]]
        observed = {field: invoke["value"].get(field) for field in read_back.get("fields", [])}
        return {"observed": observed, "proven": not missing,
                "detail": "every declared output field is present"
                if not missing else f"missing output fields: {missing}"}

    resolved_input = resolve_refs(read_back.get("input") or {}, ctx)
    reply = ctx["transport"].call(read_back["action"], resolved_input)
    if reply["ok"]:
        # Cleanup may name a row's post-invoke version (`cards.unarchive` after `cards.archive`,
        # the rotate-back of a secret); the read payload is the only honest source of it.
        ctx["read_back_value"] = reply["value"]
    observed = {"action": read_back["action"], "input": resolved_input,
                "ok": reply["ok"], "value": reply["value"],
                "error": None if reply["ok"] else (reply.get("error") or "")[:500]}

    if expect == "absent":
        if reply["ok"]:
            return {"observed": observed, "proven": False,
                    "detail": "the read still succeeds; the row was not removed"}
        text = (reply.get("error") or "").lower()
        proven = any(marker in text for marker in NOT_FOUND_MARKERS)
        return {"observed": observed, "proven": proven,
                "detail": "the read answers not-found (the row is gone)"
                if proven else f"the read failed for another reason: {reply.get('error')}"}

    if not reply["ok"]:
        return {"observed": observed, "proven": False,
                "detail": f"the read-back call failed: {reply.get('error')}"}

    if expect == "id_absent":
        needle = str(resolve_refs(read_back["id"], ctx))
        proven = not contains_id(reply["value"], needle)
        return {"observed": observed,
                "observed_id_present": not proven,
                "proven": proven,
                "detail": f"the id {needle} is absent from the read payload"
                if proven else f"the id {needle} is still in the read payload"}

    if expect == "id_absent_at":
        needle = str(resolve_refs(read_back["id"], ctx))
        try:
            scope = get_path(reply["value"], read_back["path"])
        except (KeyError, IndexError) as error:
            return {"observed": observed, "proven": False,
                    "detail": f"the read payload has no {read_back['path']}: {error}"}
        proven = not contains_id(scope, needle)
        return {"observed": observed, "proven": proven,
                "detail": f"the id {needle} is absent under {read_back['path']}"
                if proven else f"the id {needle} is still under {read_back['path']}"}

    if expect == "field":
        try:
            value = get_path(reply["value"], read_back["path"])
        except (KeyError, IndexError) as error:
            return {"observed": observed, "proven": False,
                    "detail": f"the read payload has no {read_back['path']}: {error}"}
        observed["value_at_path"] = value
        if read_back.get("not_null"):
            proven = value is not None
        elif "equals" in read_back:
            proven = value == read_back["equals"]
        else:
            proven = value is not None
        return {"observed": observed, "proven": proven,
                "detail": f"{read_back['path']} = {value!r}"}

    return {"observed": observed, "proven": False,
            "detail": f"unknown read-back expectation {expect!r}"}


# ── the runner ────────────────────────────────────────────────────────────────────────


def run_fixture(f, ctx):
    """setup -> approval -> invoke -> read-back -> cleanup; one receipt, never an exception."""
    receipt = {
        "tenant": ctx["tenant"],
        "tenant_id": ctx["tenant_id"],
        "action": f["action"],
        "class": f["class"],
        "approval": f["approval"],
        "approval_id": None,
        "dry_run": f["dry_run"],
        "setup": [],
        "invoke": None,
        "read_back": None,
        "cleanup": [],
        "residual": f["residual_reason"],
        "mode": "live",
        "proven": False,
        "stamp": ctx["stamp"],
        "note": f.get("note"),
    }

    if f["residual_reason"]:
        # A residual writes its reason, never a proof: nothing is invoked.
        receipt["mode"] = "residual"
        return receipt

    ctx = dict(ctx)
    ctx["setup"] = []
    try:
        # 1. setup
        for index, (action, raw_input) in enumerate(f["setup"]):
            ctx["prev"] = ctx["setup"][index - 1] if index else None
            resolved = resolve_refs(raw_input, ctx)
            reply = ctx["transport"].call(action, resolved)
            receipt["setup"].append({"action": action, "input": resolved, "reply": reply})
            if not reply["ok"]:
                receipt["error"] = f"setup step {index} ({action}) failed"
                return receipt
            ctx["setup"].append(reply["value"])

        # 2. the approval, for every destructive action
        invoke_input = resolve_refs(f["input"], ctx)
        ctx["invoke_input"] = invoke_input
        approval_id = None
        if f["approval"] == "required":
            approval_step = {}
            approval_id = request_and_decide(ctx["transport"], f["action"], invoke_input,
                                             ctx, approval_step)
            receipt["approval_request"] = approval_step.get("approval_request")
            receipt["approval_decide"] = approval_step.get("approval_decide")
            if not approval_id:
                detail = approval_step.get("approval_decide_error") or ""
                asked = approval_step.get("approval_request") or {}
                decided = approval_step.get("approval_decide") or {}
                detail = detail or decided.get("error") or asked.get("error") or ""
                receipt["error"] = f"the approval was not granted: {detail}"
                if "requester" in detail.lower():
                    receipt["error"] += (
                        " — the requester cannot decide its own gate under the scratch "
                        "tenant's self_approval=forbidden policy; pass --decide-actor-id of a "
                        "second active member (or --request-actor-id)")
                return receipt
        receipt["approval_id"] = approval_id

        # 3. the invocation
        invoke = ctx["transport"].call(f["action"], invoke_input, approval_id=approval_id)
        receipt["invoke"] = invoke
        if not invoke["ok"]:
            receipt["error"] = "the invocation failed"
            return receipt
        ctx["invoke"] = invoke["value"]

        # 4. the read-back
        if f["read_back"]:
            observed = evaluate_read_back(f["read_back"], ctx, invoke, approval_id)
            receipt["read_back"] = observed
            receipt["proven"] = observed["proven"]
            if not observed["proven"]:
                receipt["error"] = observed["detail"]
        else:
            receipt["error"] = "no read-back declared for a non-residual fixture"
    except Exception as error:  # a broken transport still leaves a receipt
        receipt["error"] = f"probe error: {error!r}"
        return receipt
    finally:
        # 5. cleanup runs whether the invoke succeeded or not
        try:
            for index, (action, raw_input) in enumerate(f["cleanup"]):
                ctx["prev"] = ctx["setup"][-1] if ctx["setup"] else None
                resolved = resolve_refs(raw_input, ctx)
                cleanup_approval = None
                if action in DESTRUCTIVE_ACTIONS:
                    cleanup_approval = request_and_decide(
                        ctx["transport"], action, resolved, ctx, {})
                reply = ctx["transport"].call(action, resolved,
                                              approval_id=cleanup_approval)
                receipt["cleanup"].append({"action": action, "input": resolved,
                                           "approval_id": cleanup_approval,
                                           "reply": reply})
        except Exception as error:
            receipt["cleanup"].append({"error": f"cleanup error: {error!r}"})
    return receipt


def plan_receipt(f, ctx):
    """--dry-run: the resolved plan, no invocation, proven false."""
    return {
        "tenant": ctx["tenant"],
        "tenant_id": ctx["tenant_id"],
        "action": f["action"],
        "class": f["class"],
        "approval": f["approval"],
        "approval_id": None,
        "dry_run": f["dry_run"],
        "setup": [{"action": action, "input": raw}
                  for action, raw in f["setup"]],
        "invoke": {"action": f["action"], "input": f["input"]},
        "read_back": f["read_back"],
        "cleanup": [{"action": action, "input": raw}
                    for action, raw in f["cleanup"]],
        "residual": f["residual_reason"],
        "mode": "residual" if f["residual_reason"] else "plan",
        "proven": False,
        "stamp": ctx["stamp"],
        "note": f.get("note"),
    }


def evidence_dir(stamp):
    return os.path.join(EVIDENCE_ROOT, stamp)


def write_receipt(directory, index, receipt):
    safe = re.sub(r"[^A-Za-z0-9._-]+", "-", receipt["action"])
    path = os.path.join(directory, f"{index:02d}-{safe}.json")
    with open(path, "w", encoding="utf-8") as handle:
        json.dump(receipt, handle, indent=2, sort_keys=True)
        handle.write("\n")
    return path


# ── --summary ─────────────────────────────────────────────────────────────────────────


def summary():
    by_class = {"destructive": 0, "spend": 0}
    gated = 0
    dry = []
    executable = 0
    residuals = {}
    for f in FIXTURES:
        by_class[f["class"]] += 1
        if f["approval"] == "required":
            gated += 1
        if f["dry_run"]:
            dry.append(f["action"])
        if f["residual_reason"]:
            residuals.setdefault(f["residual_reason"], []).append(f["action"])
        else:
            executable += 1
    print("fixtures: " + ", ".join(f"{k} {v}" for k, v in sorted(by_class.items()))
          + f" (total {sum(by_class.values())})")
    print(f"approval required: {gated}; approval none: {len(FIXTURES) - gated}")
    print(f"dry_run: {len(dry)} ({', '.join(sorted(dry))})")
    print(f"executable: {executable}; residual: {len(FIXTURES) - executable}")
    for reason in sorted(residuals):
        print(f"residual [{len(residuals[reason])}]: {', '.join(sorted(residuals[reason]))}")
        print(f"  reason: {reason}")
    return 0


# ── --self-test ───────────────────────────────────────────────────────────────────────


def _synthetic_round_trip_fixture():
    """A documents.delete shape, executed against a stub: the WRITE.5 round trip."""
    return fixture(
        "documents.delete", "destructive",
        {"id": "${setup.0.id}"},
        setup=[("documents.create", {"title": "self-test", "content_type": "text/markdown",
                                     "content_base64": _markdown_base64("probe\n")})],
        read_back={"action": "documents.get", "input": {"id": "${setup.0.id}"},
                   "expect": "absent"},
    )


def _self_test_refs():
    """The placeholder grammar the fixtures rely on (array paths, post-read versions)."""
    ctx = {"setup": [{"id": "p1"},
                     {"boards": [{"id": "b1"}], "version": 4}],
           "invoke": {"document": {"id": "d1"}},
           "invoke_input": {"id": "x1"},
           "read_back_value": {"card": {"version": 7}},
           "stamp": "TS", "tenant_id": "TID"}
    return [
        ("array path", resolve_refs("${setup.1.boards[0].id}", ctx) == "b1"),
        ("version path", resolve_refs("${setup.1.version}", ctx) == 4),
        ("invoke path", resolve_refs("${invoke.document.id}", ctx) == "d1"),
        ("invoke-input path", resolve_refs("${invoke_input.id}", ctx) == "x1"),
        ("post-read version", resolve_refs("${read_back_value.card.version}", ctx) == 7),
        ("embedded string", resolve_refs("probe-${stamp}", ctx) == "probe-TS"),
        ("lowercase stamp", resolve_refs("probe-${stamp_lower}", ctx) == "probe-ts"),
        ("tenant id", resolve_refs("${tenant_id}", ctx) == "TID"),
    ]


def self_test():
    failures = []

    def check(label, condition, detail=""):
        if condition:
            print(f"ok   {label}")
        else:
            failures.append(label)
            print(f"FAIL {label}{(': ' + detail) if detail else ''}")

    # The table is exactly the measured set, with exact classes and residual discipline.
    declared = [f["action"] for f in FIXTURES]
    check("no duplicate fixture", len(declared) == len(set(declared)))
    check("every measured destructive action has one fixture",
          set(declared) & DESTRUCTIVE_ACTIONS == DESTRUCTIVE_ACTIONS,
          f"missing {sorted(DESTRUCTIVE_ACTIONS - set(declared))}")
    check("every measured spend action has one fixture",
          set(declared) & SPEND_ACTIONS == SPEND_ACTIONS,
          f"missing {sorted(SPEND_ACTIONS - set(declared))}")
    check("no fixture outside the measured sets",
          set(declared) <= DESTRUCTIVE_ACTIONS | SPEND_ACTIONS,
          f"extra {sorted(set(declared) - DESTRUCTIVE_ACTIONS - SPEND_ACTIONS)}")
    for f in FIXTURES:
        expected = "destructive" if f["action"] in DESTRUCTIVE_ACTIONS else "spend"
        if f["class"] != expected:
            check(f"{f['action']}: class", False, f"{f['class']} != {expected}")
        expected_approval = "required" if expected == "destructive" else "none"
        if f["approval"] != expected_approval:
            check(f"{f['action']}: approval", False)
        if f["dry_run"] and f["action"] not in DRY_RUN_CAPABLE:
            check(f"{f['action']}: dry_run outside the measured set", False)
        if (f["residual_reason"] is None) == (f["read_back"] is None):
            check(f"{f['action']}: residual and read-back must be complementary", False)
        if f["residual_reason"] and f["setup"]:
            check(f"{f['action']}: a residual must not declare a setup", False)
        if f["residual_reason"] is not None and not f["residual_reason"].strip():
            check(f"{f['action']}: empty residual reason", False)
        for action, payload in list(f["setup"]) + list(f["cleanup"]):
            if not isinstance(payload, dict):
                check(f"{f['action']}: step input is not an object", False)
        # The handlers that call `require_precondition_with` refuse without `_version`; the
        # table must carry it for the invoke and for every cleanup that repeats the call.
        if not f["residual_reason"] and f["action"] in PRECONDITIONED_ACTIONS:
            if "_version" not in f["input"]:
                check(f"{f['action']}: preconditioned invoke input lacks _version", False)
        for action, payload in f["cleanup"]:
            if action in PRECONDITIONED_ACTIONS and "_version" not in payload:
                check(f"{f['action']}: cleanup {action} lacks _version", False)

    def names_programme(value):
        if isinstance(value, str):
            return value.strip().lower() == PROGRAMME_TENANT
        if isinstance(value, list):
            return any(names_programme(item) for item in value)
        if isinstance(value, dict):
            return any(names_programme(item) for item in value.values())
        return False

    check("no fixture input names the programme tenant",
          not any(names_programme(f["setup"]) or names_programme(f["input"])
                  or names_programme(f["cleanup"]) for f in FIXTURES))

    # WRITE.6 — the guard refuses before any transport exists.
    attempts = []

    def factory():
        attempts.append("built")
        return StubTransport({})

    for slug in (PROGRAMME_TENANT, "NonAgentic", "some-other-tenant", ""):
        try:
            scratch_session(slug, factory)
        except GuardRefusal:
            pass
        else:
            check(f"@verify=WRITE.6 guard accepts {slug!r} (it must refuse)", False)
    check("@verify=WRITE.6 the programme tenant and every other slug are refused",
          attempts == [], f"transport built {len(attempts)} time(s) before refusal")
    session = scratch_session(SCRATCH_TENANT, factory)
    check("@verify=WRITE.6 the scratch tenant is accepted", isinstance(session, StubTransport))

    # WRITE.5 — the round trip writes the receipt the issue requires.
    stub = StubTransport({
        "documents.create": {"ok": True, "value": {"id": "doc-1"}, "error": None},
        "approvals.request": {"ok": True, "value": {"id": "appr-1", "status": "pending"},
                              "error": None},
        "approvals.decide": {"ok": True, "value": {"id": "appr-1", "status": "approved"},
                             "error": None},
        "documents.delete": {"ok": True, "value": {"deleted": True}, "error": None},
        "documents.get": {"ok": False, "value": None,
                          "error": "resource_not_found: such document"},
    })
    ctx = {"tenant": SCRATCH_TENANT, "tenant_id": SCRATCH_TENANT_ID, "stamp": "SELFTEST",
           "transport": stub, "request_actor": None, "decide_actor": None}
    receipt = run_fixture(_synthetic_round_trip_fixture(), ctx)
    required_keys = {"tenant", "action", "class", "approval_id", "read_back", "cleanup",
                     "residual", "dry_run", "proven"}
    check("@verify=WRITE.5 the receipt carries every required key",
          required_keys <= set(receipt), f"missing {sorted(required_keys - set(receipt))}")
    check("@verify=WRITE.5 the round trip is proven", receipt["proven"] is True,
          str(receipt.get("error")))
    check("@verify=WRITE.5 the receipt names the scratch tenant and the approval",
          receipt["tenant"] == SCRATCH_TENANT and receipt["approval_id"] == "appr-1")
    sequence = [call["action"] for call in stub.calls]
    check("@verify=WRITE.5 the order is setup -> request -> decide -> invoke -> read-back",
          sequence == ["documents.create", "approvals.request", "approvals.decide",
                       "documents.delete", "documents.get"], str(sequence))
    check("@verify=WRITE.5 the read-back observed absence",
          isinstance(receipt["read_back"], dict) and receipt["read_back"]["proven"] is True)
    check("@verify=WRITE.5 cleanup is recorded as a list", isinstance(receipt["cleanup"], list))

    # A residual can never be proven: its receipt has the reason and no approval.
    residual = next(f for f in FIXTURES if f["residual_reason"])
    ctx_residual = dict(ctx, transport=StubTransport({}))
    residual_receipt = run_fixture(residual, ctx_residual)
    check("a residual writes its reason and is never proven",
          residual_receipt["mode"] == "residual"
          and residual_receipt["residual"] == residual["residual_reason"]
          and residual_receipt["proven"] is False
          and residual_receipt["approval_id"] is None
          and residual_receipt["read_back"] is None)

    # The plan receipt carries the same required keys and is never proven.
    plan = plan_receipt(_synthetic_round_trip_fixture(), ctx)
    check("a plan receipt is never proven and still carries the schema",
          plan["mode"] == "plan" and plan["proven"] is False
          and required_keys <= set(plan))

    # The placeholder grammar every fixture depends on.
    for label, passed in _self_test_refs():
        check(f"placeholder: {label}", passed)

    if failures:
        print(f"\nSELF-TEST FAILED: {len(failures)} check(s)")
        return 1
    print("\nSELF-TEST PASSED")
    return 0


# ── --live ────────────────────────────────────────────────────────────────────────────


def select_fixtures(args):
    selected = FIXTURES
    if args.class_:
        selected = [f for f in selected if f["class"] == args.class_]
    if args.only:
        wanted = set(args.only)
        selected = [f for f in selected if f["action"] in wanted]
        missing = wanted - {f["action"] for f in selected}
        if missing:
            raise SystemExit(f"FAILED: --only names unknown actions: {sorted(missing)}")
    if args.limit is not None:
        selected = selected[:args.limit]
    return selected


def run_live(args):
    # The guard is the first statement: no transport, no invocation, before any other work.
    tenant = assert_scratch_tenant(args.tenant)
    selected = select_fixtures(args)
    if not selected:
        raise SystemExit("FAILED: no fixtures selected")
    stamp = args.stamp or datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    directory = evidence_dir(stamp)
    os.makedirs(directory, exist_ok=True)
    ctx = {"tenant": tenant, "tenant_id": SCRATCH_TENANT_ID, "stamp": stamp,
           "request_actor": args.request_actor_id, "decide_actor": args.decide_actor_id}

    if args.dry_run:
        print(f"mode: dry run (plan only; nothing is invoked)")
        print(f"evidence: {directory}")
        for index, f in enumerate(selected):
            receipt = plan_receipt(f, ctx)
            path = write_receipt(directory, index, receipt)
            state = "residual" if f["residual_reason"] else "plan"
            print(f"{index:02d} {f['action']:<32} {f['class']:<12} {state:<8} {path}")
        summary_path = os.path.join(directory, "summary.json")
        with open(summary_path, "w", encoding="utf-8") as handle:
            json.dump({"mode": "dry_run", "tenant": tenant, "stamp": stamp,
                       "count": len(selected),
                       "actions": [f["action"] for f in selected]},
                      handle, indent=2, sort_keys=True)
            handle.write("\n")
        print(f"summary: {summary_path}")
        return 0

    transport = ShellTransport(tenant)
    ctx["transport"] = transport
    receipts = []
    failed = 0
    print(f"tenant: {tenant} ({SCRATCH_TENANT_ID})")
    print(f"evidence: {directory}")
    # The rule policies need one published delegation per run; it is a tenant row, not a fixture
    # receipt, so its two calls are recorded in summary.json.
    delegation = None
    if any(f["approval"] == "required" and not f["residual_reason"] for f in selected):
        document_id, delegation = ensure_delegation(transport, ctx)
        if document_id:
            ctx["delegation_ref"] = document_id
            print(f"delegation: {document_id} (created and published for this run)")
        else:
            print("FAILED: the run's delegation document could not be created and published",
                  file=sys.stderr)
            print(json.dumps(delegation, indent=2, sort_keys=True), file=sys.stderr)
            return 1
    for index, f in enumerate(selected):
        receipt = run_fixture(f, ctx)
        receipts.append(receipt)
        path = write_receipt(directory, index, receipt)
        if receipt["mode"] == "residual":
            state = "residual"
        elif receipt["proven"]:
            state = "PROVEN"
        else:
            state = "FAILED"
            failed += 1
        print(f"{index:02d} {f['action']:<32} {f['class']:<12} {state:<8} "
              f"{receipt.get('error') or ''} {path}")
    proven = sum(1 for receipt in receipts if receipt["proven"])
    residuals = sum(1 for receipt in receipts if receipt["mode"] == "residual")
    summary_path = os.path.join(directory, "summary.json")
    with open(summary_path, "w", encoding="utf-8") as handle:
        json.dump({"mode": "live", "tenant": tenant, "tenant_id": SCRATCH_TENANT_ID,
                   "stamp": stamp, "count": len(receipts), "proven": proven,
                   "residual": residuals, "failed": failed,
                   "delegation": delegation,
                   "actions": [receipt["action"] for receipt in receipts]},
                  handle, indent=2, sort_keys=True)
        handle.write("\n")
    print(f"proven: {proven}; residual: {residuals}; failed: {failed}")
    print(f"summary: {summary_path}")
    # A failed execution is red: the receipts say why, and the exit code says the suite is not
    # green. Residuals are named gaps, not failures.
    return 1 if failed else 0


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="conveyor#2084 P3 — the scratch-tenant destructive/spend probe")
    parser.add_argument("--self-test", action="store_true",
                        help="offline: prove the tenant guard, the table and the receipt")
    parser.add_argument("--summary", action="store_true",
                        help="offline: exact fixture counts and residual reasons")
    parser.add_argument("--live", action="store_true",
                        help="run the probes through the operator path")
    parser.add_argument("--tenant", help="the tenant slug; only the scratch tenant is accepted")
    parser.add_argument("--limit", type=int, help="run only the first N selected fixtures")
    parser.add_argument("--class", dest="class_", choices=["destructive", "spend"],
                        help="run only one class")
    parser.add_argument("--only", action="append", metavar="ACTION",
                        help="run only this action (repeatable)")
    parser.add_argument("--dry-run", action="store_true",
                        help="with --live: write plan receipts and invoke nothing")
    parser.add_argument("--stamp", help="the evidence stamp (default: UTC now)")
    parser.add_argument("--request-actor-id",
                        help="the member approvals.request acts as (default: tenant actor)")
    parser.add_argument("--decide-actor-id",
                        help="the member approvals.decide acts as (default: tenant actor)")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if args.summary:
        return summary()
    if args.live:
        if not args.tenant:
            raise SystemExit("FAILED: --live requires --tenant claims-scratch-conveyor")
        try:
            return run_live(args)
        except GuardRefusal as refusal:
            print(str(refusal), file=sys.stderr)
            return 2
    parser.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())
