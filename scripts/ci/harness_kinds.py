#!/usr/bin/env python3
"""harness_kinds — what kind of evidence does a `scripts/ci/tests/*.sh` harness carry?

`scenario_attest.py` accepts an `ok: <id>` verdict line from a declared harness as proof of a
scenario. That line is only as strong as the harness behind it:

  executed            runs a real test runner command or a test module (`test_*.py`) — code under
                      test ran. Invoking an arbitrary repository helper script or mentioning a
                      script's own `--self-test` flag is NOT by itself an executed test runner: a
                      helper is classified by what the harness itself reads/does (source-seam,
                      receipt-read, offline-behavioural), never promoted to `executed`;
  offline-behavioural drives the behaviour offline through fixtures/throwaway repositories, so the
                      assertion follows a run even though no live service was reached;
  source-seam         greps source text, wiring, specs or configuration for literal needles — the
                      seam is present, but nothing ran;
  receipt-read        reads a committed receipt/evidence JSON or markdown record and asserts its
                      fields — a record exists, but nothing ran at this head.

Only the first two can prove a UI (`test:web`/e2e) or `live:`/`produced:` scenario on their own;
a `source-seam` or `receipt-read` harness is refused for those scenario classes unless an executed
run (the web JUnit at the head) or an allow-listed produced record is supplied.

The derivation is a pure function of the script text and a declared override map
(`scripts/ci/harness-kinds.json`) for the ambiguous scripts whose evidence nature a text heuristic
cannot pin (for example a harness whose only executable call is a static checker). It is
deterministic: the same text and map always produce the same kind, and fixtures exercise every
rule.

    harness_kinds.py --classify PATH...          # one line per harness
    harness_kinds.py --repo [--json]             # every scripts/ci/tests/*.sh
    harness_kinds.py --self-test                 # fixture matrix for the derivation
"""

from __future__ import annotations

import argparse
import functools
import json
import re
import sys
import tempfile
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
HARNESS_DIR = "scripts/ci/tests"
OVERRIDES_PATH = Path(__file__).resolve().with_name("harness-kinds.json")

KINDS = ("executed", "offline-behavioural", "source-seam", "receipt-read")
REFUSED_KINDS = frozenset({"source-seam", "receipt-read"})
REFUSED_SCENARIO_KINDS = frozenset({"ui", "live", "produced"})

# Command-position test runners. A literal string such as `"npx playwright test" not in cmd` is
# not an invocation, so callers pass unquoted text.
RUNNER_RE = re.compile(
    r"(?:^|[;&|(]\s*|\n\s*|\bthen\s+|\bdo\s+|\bexec\s+|\bcd\s+\S+\s*&&\s*)"
    r"(?:pytest|py\.test|node\s+--test|npm\s+test|npx\s+playwright(?:\s+test)?|playwright\s+test"
    r"|vitest|bun\s+test|cargo\s+(?:test|nextest|build|run|check)|go\s+test)\b"
)
SUBPROC_RUNNER_RE = re.compile(
    r"""["'](?:pytest|node|npx|playwright|cargo|npm|bun|go|vitest)["']\s*,\s*["'](?:--?test|test|nextest|playwright|build|run)["']"""
)
SUBJECT_SCRIPT_RE = re.compile(
    r"""(?:python3?|bash|sh|node)\s+(?:-I\s+)?(?:\$?\{?(?:ROOT|root|REPO|repo|tmp)\}?/?)?["']?(?:\./)?(?:scripts|docs/design/scripts)/([A-Za-z0-9_./-]+)"""
)
SELF_TEST_RE = re.compile(r"--self-test\b")
TEST_MODULE_RE = re.compile(r"(?:^|/)tests?/test_[A-Za-z0-9_]+\.py\b|/test_[A-Za-z0-9_]+\.py\b")
FIXTURE_RE = re.compile(
    r"mktemp\s+-d|tempfile\.mkdtemp|TemporaryDirectory|git\s+-C\s+\"?\$?tmp|git\s+init"
    r"|cat\s*>\s*\"?\$?\{?tmp|\.write_text\("
)
SUBPROC_RE = re.compile(r"\bsubprocess\.(?:run|Popen|check_output|check_call|call)\b|\bos\.system\b")
GIT_ONLY_RE = re.compile(
    r"[\"']git[\"']|\bmerge-base\b|\bcat-file\b|\brev-parse\b|\bshow\b|\blog\b|\bls-files\b"
)
EVIDENCE_PATH_RE = re.compile(
    r"docs/(?:evidence|design/data|closeouts|reports)/[A-Za-z0-9_./*?{}-]+"
)
GREP_RE = re.compile(r"\b(?:grep|egrep|fgrep|rg)\b")
SOURCE_EXT_RE = re.compile(
    r"[A-Za-z0-9_./-]+\.(?:rs|ts|tsx|jsx|js|svelte|vue|css|html|py|toml|yaml|yml|sh)\b"
)
COMMAND_RE = re.compile(r"(?:^|[;&|(]\s*|\n\s*)(?:python3?|bash|sh|node|awk|jq)\s")
PY_HEREDOC_RE = re.compile(r"python3?\s+(?:-[^\n]*\s+)?[^\n]*<<-?\s*['\"]?([A-Za-z_][A-Za-z0-9_]*)['\"]?")

# A script invocation that only validates committed data/source is a static check, not behaviour
# under test. Excluded from behavioural execution; such harnesses are classified by what they read.
STATIC_CHECKERS = frozenset(
    {
        "build-v2-coverage.py",
        "receipts_check.py",
        "fetch-design-pack.sh",
        "t18_capability.py",
        "release-receipt.py",
        "web_no_fixture.sh",
    }
)

# Scenario classes: a UI scenario is `test:web`/e2e-tagged; a live/produced one is a `live:` or
# `produced:` command or a release/seed/live-probe id. The exact names are declared in the JSON map.
E2E_TAG_RE = re.compile(r"@verify\s*[=:]\s*([A-Za-z0-9._:/-]+)")
PRODUCED_CMD_RE = re.compile(r"^(?:live|produced)\s*:", re.IGNORECASE)
UI_ID_RE = re.compile(r"^UI(?:[.\-_:]|$)", re.IGNORECASE)
LIVE_ID_RE = re.compile(
    r"^(?:LIVE(?:JOB)?|REL|RESL|SEED|SEEDA|STRATA|T20LIVE)(?:[.\-_:]|$)", re.IGNORECASE
)
UI_CONTEXT_RE = re.compile(
    r"apps/web/e2e|apps/walk/e2e|walk-game/e2e|/e2e/|\.spec\.ts\b|playwright\s+test", re.IGNORECASE
)


REGISTRY_SCHEMA = "harness-kinds/v1"
SCENARIO_CLASSES = frozenset({"ui", "live", "produced", "plain"})


def _base_registry(errors: list[str] | None = None) -> dict:
    return {
        "schema": REGISTRY_SCHEMA,
        "kinds": list(KINDS),
        "overrides": {},
        "scenario_classes": {},
        "errors": list(errors or []),
    }


def load_registry(path: Path | None = None, root: Path | None = None) -> dict:
    """The declared override map and scenario-class map, failing closed on a bad registry.

    A missing or malformed file, an unknown kind/class, or an override key naming no existing
    harness under `scripts/ci/tests` is reported in `errors`; `classify_path` refuses to derive a
    lenient kind when the registry is invalid.
    """
    path = path or OVERRIDES_PATH
    root = root or REPO_ROOT
    try:
        raw = path.read_text(encoding="utf-8")
    except OSError as error:
        return _base_registry([f"harness-kinds registry {path} is unreadable: {error}"])
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as error:
        return _base_registry([f"harness-kinds registry {path} is not valid JSON: {error}"])
    if not isinstance(data, dict):
        return _base_registry([f"harness-kinds registry {path} is not a JSON object"])
    errors: list[str] = []
    schema = data.get("schema")
    if schema not in (None, REGISTRY_SCHEMA):
        errors.append(f"harness-kinds registry schema is {schema!r}, expected {REGISTRY_SCHEMA!r}")
    overrides_raw = data.get("overrides", {})
    if not isinstance(overrides_raw, dict):
        errors.append("`overrides` must be an object")
        overrides_raw = {}
    overrides: dict[str, str] = {}
    for key_raw, kind_raw in overrides_raw.items():
        key, kind = str(key_raw), str(kind_raw)
        if kind not in KINDS:
            errors.append(f"override {key!r} declares unknown kind {kind!r}")
        key_path = Path(key)
        if not key or key_path.is_absolute() or ".." in key_path.parts or not (
            root / HARNESS_DIR / key_path
        ).is_file():
            errors.append(f"override key {key!r} names no existing harness under {HARNESS_DIR}")
        overrides[key] = kind
    scenario_raw = data.get("scenario_classes", {})
    scenario_classes: dict[str, str] = {}
    if not isinstance(scenario_raw, dict):
        errors.append("`scenario_classes` must be an object")
    else:
        for key_raw, value_raw in scenario_raw.items():
            key, value = str(key_raw), str(value_raw)
            if value not in SCENARIO_CLASSES:
                errors.append(f"scenario class for {key!r} is unknown: {value!r}")
            scenario_classes[key] = value
    return {
        "schema": REGISTRY_SCHEMA,
        "kinds": list(KINDS),
        "overrides": overrides,
        "scenario_classes": scenario_classes,
        "errors": errors,
    }


def _heredoc_lines(lines: list[str]) -> tuple[list[str], list[bool]]:
    """Return (code lines, is_python_heredoc) with shell comments removed and non-python
    heredoc bodies dropped (they are error prose or fixture data, not executable assertions)."""
    out: list[str] = []
    python_body: list[bool] = []
    stack: list[tuple[str, bool, bool]] = []  # (delimiter, strip_tabs, is_python)
    # Determine the delimiter of each heredoc opener and whether its consumer is python.
    for raw in lines:
        if stack:
            delim, strip_tabs, is_python = stack[-1]
            candidate = raw.lstrip("\t") if strip_tabs else raw
            if candidate.rstrip("\r\n") == delim:
                stack.pop()
                continue
            if is_python:
                stripped = raw.lstrip()
                if stripped.startswith("#"):
                    continue
                out.append(raw)
                python_body.append(True)
            continue
        stripped = raw.lstrip()
        if stripped.startswith("#") and not stripped.startswith("#!"):
            continue
        out.append(raw)
        python_body.append(False)
        openers = list(re.finditer(r"(<<-?)\s*['\"]?([A-Za-z_][A-Za-z0-9_]*)['\"]?", raw))
        is_python_line = bool(re.search(r"\bpython3?\b", raw))
        for m in openers:
            delim = m.group(2)
            is_python = is_python_line or delim.upper().startswith("PY")
            stack.append((delim, m.group(1) == "<<-", is_python))
    return out, python_body


def _strip_quotes(text: str) -> str:
    text = re.sub(r'"(?:[^"\\]|\\.)*"', '""', text)
    return re.sub(r"'[^']*'", "''", text)


def _subproc_behaviour(code_lines: list[str]) -> bool:
    """Whether an embedded Python subprocess runs something other than a read-only git probe."""
    for i, line in enumerate(code_lines):
        if not SUBPROC_RE.search(line):
            continue
        window = "\n".join(code_lines[i : i + 6])
        if GIT_ONLY_RE.search(window) and not re.search(
            r"subprocess\.[A-Za-z_]+\(\s*\[\s*[\"'](?:python3?|bash|sh|node|pytest)", window
        ):
            continue
        return True
    return False


def classify_text(
    text: str, name: str = "", overrides: dict[str, str] | None = None
) -> dict:
    """Deterministic classification of one harness's text.

    Returns `{"kind", "source", "reason", "signals"}`. `overrides` maps a harness basename to a
    declared kind; an override always wins and is marked `source: "override"`.
    """
    overrides = overrides if overrides is not None else {}
    if name and name in overrides:
        kind = overrides[name]
        if kind not in KINDS:
            kind = "source-seam"
        return {
            "kind": kind,
            "source": "override",
            "reason": f"declared override in harness-kinds.json ({kind})",
            "signals": {},
        }
    raw_lines = text.splitlines()
    code_lines, is_python = _heredoc_lines(raw_lines)
    code = "\n".join(code_lines)
    joined_python = "\n".join(line for line, py in zip(code_lines, is_python) if py)
    unquoted = _strip_quotes(code)
    signals: dict = {}
    signals["runner"] = bool(
        RUNNER_RE.search(unquoted) or SUBPROC_RUNNER_RE.search(joined_python)
    )
    scripts = [m.group(1) for m in SUBJECT_SCRIPT_RE.finditer(code)]
    subject_scripts = [
        s for s in scripts if not s.startswith("ci/tests/") and Path(s).name not in STATIC_CHECKERS
    ]
    signals["test_module"] = any(TEST_MODULE_RE.search(s) for s in scripts)
    signals["selftest"] = bool(SELF_TEST_RE.search(code))
    signals["fixtures"] = bool(FIXTURE_RE.search(code))
    signals["subproc"] = _subproc_behaviour(code_lines)
    signals["evidence_paths"] = len(set(EVIDENCE_PATH_RE.findall(code)))
    signals["grep"] = len(GREP_RE.findall(code))
    signals["source_refs"] = len(set(SOURCE_EXT_RE.findall(code)))
    signals["scripts"] = sorted(set(subject_scripts))
    signals["commands"] = bool(COMMAND_RE.search(unquoted))
    signals["python_heredoc"] = bool(PY_HEREDOC_RE.search(text))

    if signals["runner"]:
        kind, reason = "executed", "runs a test runner command"
    elif signals["test_module"]:
        kind, reason = "executed", "runs a test module"
    elif signals["fixtures"] and (signals["subproc"] or signals["scripts"] or signals["commands"]):
        kind, reason = "offline-behavioural", "fixture-driven behavioural execution"
    elif signals["evidence_paths"]:
        kind, reason = "receipt-read", "reads committed receipt/evidence records"
    elif signals["grep"] or signals["source_refs"]:
        kind, reason = "source-seam", "inspects source text/wiring"
    elif signals["subproc"]:
        kind, reason = "offline-behavioural", "runs behavioural subprocesses"
    elif signals["commands"]:
        kind, reason = "offline-behavioural", "drives repository commands offline"
    else:
        kind, reason = "source-seam", "no behavioural execution found"
    return {"kind": kind, "source": "derived", "reason": reason, "signals": signals}


def classify_path(
    path: Path,
    root: Path | None = None,
    overrides: dict[str, str] | None = None,
    registry: dict | None = None,
) -> dict:
    """Classify one harness file; the override key is the path relative to `scripts/ci/tests`."""
    root = root or REPO_ROOT
    if registry is None:
        registry = (
            load_registry()
            if overrides is None
            else {"overrides": overrides, "scenario_classes": {}, "errors": []}
        )
    try:
        rel = path.resolve().relative_to(root.resolve()).as_posix()
    except ValueError:
        rel = path.as_posix()
    key = rel[len(HARNESS_DIR) + 1 :] if rel.startswith(HARNESS_DIR + "/") else path.name
    if registry.get("errors"):
        return {
            "harness": rel,
            "name": path.name,
            "kind": "source-seam",
            "source": "error",
            "reason": "harness-kinds registry is invalid (fail closed): "
            + "; ".join(str(error) for error in registry["errors"]),
            "signals": {},
        }
    try:
        text = path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return {
            "harness": rel,
            "name": path.name,
            "kind": "source-seam",
            "source": "derived",
            "reason": "unreadable harness file",
            "signals": {},
        }
    result = classify_text(text, path.name, registry["overrides"])
    # The override map is keyed by basename relative to scripts/ci/tests; support nested paths too.
    if result["source"] == "derived" and key in registry["overrides"]:
        result = classify_text(text, key, registry["overrides"])
    return {"harness": rel, "name": path.name, **result}


def classify_repo(root: Path | None = None) -> dict[str, dict]:
    """Every `scripts/ci/tests/*.sh` harness under `root`, deterministically sorted."""
    root = (root or REPO_ROOT).resolve()
    harnesses = sorted((root / HARNESS_DIR).glob("*.sh"))
    out: dict[str, dict] = {}
    for path in harnesses:
        info = classify_path(path, root)
        out[info["harness"]] = info
    return out


@functools.lru_cache(maxsize=8)
def _e2e_tags_cached(root_str: str) -> frozenset[str]:
    root = Path(root_str)
    tags: set[str] = set()
    for dirpath in (root / "apps", root / "crates"):
        if not dirpath.is_dir():
            continue
        for path in dirpath.rglob("*"):
            if not path.is_file():
                continue
            if any(part in {".git", "target", "node_modules", "dist"} for part in path.parts):
                continue
            parts = {part.lower() for part in path.parts}
            suffix = path.suffix.lower()
            if suffix not in {".ts", ".tsx", ".js", ".jsx", ".feature"}:
                continue
            if not (
                suffix == ".feature"
                or "e2e" in parts
                or "features" in parts
                or path.name.endswith(".spec.ts")
                or path.name.endswith(".spec.js")
            ):
                continue
            try:
                text = path.read_text(encoding="utf-8", errors="replace")
            except OSError:
                continue
            tags.update(E2E_TAG_RE.findall(text))
    return frozenset(tags)


def e2e_tags(root: Path | None = None) -> set[str]:
    """Every `@verify` id tagged in a Playwright/e2e spec or feature under the repository."""
    return set(_e2e_tags_cached(str((root or REPO_ROOT).resolve())))


def header_text(text: str, lines: int = 60) -> str:
    """The harness header (first lines, before fixture heredocs) used for UI context."""
    collected: list[str] = []
    for line in text.splitlines()[:lines]:
        collected.append(line)
        if "<<" in line and not line.lstrip().startswith("#"):
            break
    return "\n".join(collected)


def scenario_kind(
    verify_id: str,
    command: str = "",
    route: str = "",
    root: Path | None = None,
    context_text: str = "",
    registry: dict | None = None,
    harness_ui: bool = False,
) -> str:
    """Classify a scenario id as `ui`, `live`, `produced` or `plain`.

    A scenario is UI when its route is `test:web`, its command cites an e2e spec, its id is
    UI-prefixed, or its harness is a UI/e2e harness (its header cites an e2e spec or Playwright
    test). A repo-wide e2e tag is deliberately NOT used: ids collide across units (GATE.3, P2.1,
    U3.1) and dragged unrelated structural harnesses into the UI class.
    A scenario is live/produced when its route is `produced`, its command starts `live:`/`produced:`,
    its id is release/seed/live-probe prefixed, or an optional explicit `scenario_classes` map
    (absent in the repository registry, empty by default) says so.
    """
    registry = registry or load_registry()
    mapped = registry.get("scenario_classes", {}).get(verify_id)
    if mapped in {"ui", "live", "produced", "plain"}:
        return mapped
    cmd = (command or "").strip().strip("`").strip()
    if route == "produced" or PRODUCED_CMD_RE.match(cmd):
        return "produced"
    if route == "test:web":
        return "ui"
    if re.search(r"\.spec\.(?:ts|tsx|js|jsx)\b|/e2e/", cmd):
        return "ui"
    if UI_ID_RE.match(verify_id):
        return "ui"
    if LIVE_ID_RE.match(verify_id):
        return "live"
    if harness_ui or (context_text and UI_CONTEXT_RE.search(context_text)):
        return "ui"
    return "plain"


def refusal_reason(
    kind: str,
    verify_id: str,
    scenario: str,
) -> str | None:
    """Why a harness kind cannot prove the scenario on its own, or None when it may."""
    if kind in REFUSED_KINDS and scenario in REFUSED_SCENARIO_KINDS:
        return (
            f"the harness is `{kind}` and cannot alone prove the `{scenario}` scenario "
            f"`{verify_id}`; an executed run or an attested record at the head is required"
        )
    return None


def self_test() -> int:
    failures = total = 0

    def check(name: str, condition: bool, detail: str = "") -> None:
        nonlocal failures, total
        total += 1
        if condition:
            print(f"ok: {name}")
        else:
            failures += 1
            print(f"FAIL: {name}{': ' + detail if detail else ''}")

    seam = "#!/usr/bin/env bash\n# @verify=S.1\nfile_has() { grep -qF -- \"$2\" \"$1\"; }\nfile_has apps/x.rs 'fn main'\necho 'ok: S.1'\n"
    receipt = "#!/usr/bin/env bash\n# @verify=R.1\nneed_grep docs/evidence/r.md 'MEASURED'\necho 'ok: R.1'\n"
    behavioural = (
        "#!/usr/bin/env bash\ntmp=$(mktemp -d)\n"
        "cat > \"$tmp/in.txt\" <<'EOF'\nvalue\nEOF\n"
        "python3 -I scripts/ci/tool.py --check \"$tmp/in.txt\"\necho 'ok: B.1'\n"
    )
    executed = "#!/usr/bin/env bash\npytest -q tests\necho 'ok: E.1'\n"
    for label, text, want in (
        ("source grep is source-seam", seam, "source-seam"),
        ("committed receipt read is receipt-read", receipt, "receipt-read"),
        ("fixture-driven script is offline-behavioural", behavioural, "offline-behavioural"),
        ("pytest is executed", executed, "executed"),
        ("a quoted runner mention is not an invocation", 'echo "npx playwright test" | grep -qF test\necho ok\n', "source-seam"),
        ("an override wins over derivation", "grep -q x f\n", "receipt-read"),
    ):
        overrides = {"override.sh": "receipt-read"} if "override" in label else {}
        got = classify_text(text, "override.sh" if "override" in label else "fixture.sh", overrides)["kind"]
        check(label, got == want, f"got {got}")
    check(
        "a source-seam harness is refused for a UI scenario",
        refusal_reason("source-seam", "X.1", "ui") is not None,
    )
    check(
        "a receipt-read harness is refused for a live scenario",
        refusal_reason("receipt-read", "X.1", "live") is not None,
    )
    check(
        "an offline-behavioural harness is not refused for a UI scenario",
        refusal_reason("offline-behavioural", "X.1", "ui") is None,
    )
    check(
        "a source-seam harness is not refused for a plain scenario",
        refusal_reason("source-seam", "X.1", "plain") is None,
    )
    check(
        "a --self-test mention alone is not an executed test runner",
        classify_text(
            "#!/usr/bin/env bash\nif [ \"${1:-}\" = \"--self-test\" ]; then echo ok; fi\n"
            "file_has apps/x.rs 'fn main'\necho 'ok: S.1'\n",
            "fixture.sh",
        )["kind"]
        == "source-seam",
    )
    check(
        "an arbitrary helper-script invocation is not executed",
        classify_text(
            "#!/usr/bin/env bash\npython3 -I scripts/ci/tool.py --self-test\necho 'ok: H.1'\n",
            "fixture.sh",
        )["kind"]
        == "source-seam",
    )
    check(
        "a test module invocation is executed",
        classify_text(
            "#!/usr/bin/env bash\npython3 -I scripts/ci/tests/test_helper.py\necho 'ok: T.1'\n",
            "fixture.sh",
        )["kind"]
        == "executed",
    )
    check("a produced command is classified produced", scenario_kind("X.1", "live: thing") == "produced")
    check("a UI-prefixed id is classified ui", scenario_kind("UI.16") == "ui")
    check("a release id is classified live", scenario_kind("REL.5") == "live")
    check(
        "an e2e command is classified ui",
        scenario_kind("X.1", "apps/web/e2e/x.spec.ts::X.1") == "ui",
    )
    check(
        "a declared scenario class override wins",
        scenario_kind("X.1", registry={"scenario_classes": {"X.1": "live"}}) == "live",
    )
    # A repo-wide e2e tag must not turn an unrelated structural harness's id into ui (collisions
    # GATE.3, P2.1, U3.1); only UI harness/context does.
    collision_root = Path(tempfile.mkdtemp(prefix="hk-collision-"))
    (collision_root / "apps/web/e2e").mkdir(parents=True)
    (collision_root / "apps/web/e2e/x.spec.ts").write_text(
        'test("@verify=GATE.3 a web case", () => {});\n', encoding="utf-8"
    )
    check(
        "a repo-wide e2e tag does not classify a non-UI harness id as ui",
        scenario_kind("GATE.3", root=collision_root) == "plain",
    )
    check(
        "a harness with UI context still classifies its id as ui",
        scenario_kind("GATE.3", root=collision_root, context_text="apps/web/e2e/x.spec.ts") == "ui",
    )
    # The registry fails closed: every override key exists, a malformed or missing map is an error,
    # and classification refuses to derive a lenient kind from a broken registry.
    registry = load_registry()
    check(
        "the repository harness-kinds registry is valid",
        registry["errors"] == [],
        "; ".join(registry["errors"]),
    )
    missing_keys = [
        key
        for key in registry["overrides"]
        if not (REPO_ROOT / HARNESS_DIR / key).is_file()
    ]
    check(
        "every override key names an existing harness",
        not missing_keys,
        f"missing {missing_keys}",
    )
    broken = Path(tempfile.mkdtemp(prefix="hk-registry-")) / "harness-kinds.json"
    broken.write_text("{not json", encoding="utf-8")
    broken_registry = load_registry(broken, root=REPO_ROOT)
    check(
        "a malformed harness-kinds.json is reported, not swallowed",
        bool(broken_registry["errors"]),
    )
    missing_registry = load_registry(broken.parent / "absent.json", root=REPO_ROOT)
    check(
        "a missing harness-kinds.json is reported, not swallowed",
        bool(missing_registry["errors"]),
    )
    fail_closed = classify_path(
        REPO_ROOT / "scripts/ci/tests/scenario_attest.sh", REPO_ROOT, registry=broken_registry
    )
    check(
        "classification fails closed on an invalid registry",
        fail_closed["kind"] == "source-seam"
        and fail_closed["source"] == "error"
        and "fail closed" in fail_closed["reason"],
        repr(fail_closed),
    )
    print(f"{total - failures} passing, {failures} failing")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("paths", nargs="*", metavar="PATH")
    parser.add_argument("--classify", action="store_true", help="classify the named harness files")
    parser.add_argument("--repo", action="store_true", help="classify every repository harness")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    registry = load_registry()
    if registry["errors"]:
        for error in registry["errors"]:
            print(f"harness_kinds: FAIL: {error}", file=sys.stderr)
        return 1
    if args.repo:
        result = classify_repo(REPO_ROOT)
        if args.json:
            print(json.dumps(result, indent=2, sort_keys=True))
        else:
            counts: dict[str, int] = {}
            for info in result.values():
                counts[info["kind"]] = counts.get(info["kind"], 0) + 1
            for key in KINDS:
                print(f"{key}: {counts.get(key, 0)}")
        return 0
    if not args.paths:
        parser.error("provide PATH... or --repo")
    rows = []
    for raw in args.paths:
        path = Path(raw)
        if not path.is_absolute():
            candidate = REPO_ROOT / path
            path = candidate if candidate.exists() else path
        if not path.is_file():
            print(f"harness_kinds: {raw} does not exist", file=sys.stderr)
            return 2
        rows.append(classify_path(path))
    if args.json:
        print(json.dumps(rows, indent=2, sort_keys=True))
    else:
        for info in rows:
            print(f"{info['kind']}\t{info['harness']}\t{info['source']}\t{info['reason']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
