#!/usr/bin/env python3
"""Static web-wire-model drift check — no Rust compile needed.

`apps/web` decodes server responses into `Deserialize` structs (`apps/web/src/models.rs` and the
per-screen wire structs). When the server renames a field, drops it or changes its type, the
console does not fail at compile time: it fails at runtime with a serde "missing field" (which
used to be misreported as `network: ...`). This check compares every web wire struct against
the server's view structs so that drift fails here instead.

How it reads the two sides:
  * web: every struct in `apps/web/src/**/*.rs` deriving `Deserialize` (serialized field name,
    resolved type, whether it has `#[serde(default)]` / is `Option<...>`).
  * server: every struct under `crates/**/*.rs` (tests and e2e excluded).
  * a web struct with the same name as a server struct (or a documented alias below) must have
    every field present on at least one same-name server struct with a compatible type.
  * web structs with no server counterpart (hand-built JSON projections, local view structs) are
    skipped; `JSON_PROJECTIONS` documents the ones that mirror a hand-built JSON body instead of
    a struct.

Usage:
    check-web-wire-models.py [--repo DIR] [--quiet] [--verbose]
    check-web-wire-models.py --self-test
Exit: 0 consistent, 1 drift, 2 unreadable input.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys
import tempfile
from dataclasses import dataclass

# Web struct name -> server struct name for wire views whose names differ between the two sides.
ALIASES = {
    "ApprovalDecision": "ApprovalDecisionOut",
    "UsageRow": "UsageRowView",
    "ActionSpec": "ActionSpecView",
    "ActionEntry": "ActionManifestEntry",
    "DocumentRow": "DocumentOut",
    "RevisionRow": "DocumentRevisionOut",
    "VersionRow": "VersionSummaryOut",
    "ThreadRow": "MessageThreadOut",
    "NoteRow": "NoteOut",
    "Revision": "RevisionMetaOut",
    "ValidationRun": "ValidationRunOut",
    "ElementTrace": "ElementTraceOut",
}

# Web structs that mirror a hand-built JSON body rather than a single server struct. Their
# fields are still validated at runtime by the screens; this list records why no struct
# comparison applies.
JSON_PROJECTIONS = {
    "ProjectView": "crates/api/src/board.rs adds `repositories` to the action's ProjectView",
    "CardOut": "the board card page merges `task_lists` onto the card JSON",
    "ToolCallOut": "tool-call audit JSON projection (toolkit_version/http_status); name collides with metrics::ToolCallOut",
}

WEB_ROOT = "apps/web/src"
SERVER_ROOT = "crates"

STRUCT_RE = re.compile(
    r"((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?struct\s+(\w+)(?:<[^>{}]*>)?\s*\{",
    re.S,
)


@dataclass
class Field:
    serialized: str
    ty: str
    default: bool
    name: str


@dataclass
class Model:
    name: str
    path: str
    fields: list[Field]


def strip_comments(text: str) -> str:
    return re.sub(r"//[^\n]*", "", text)


def split_top_level(body: str) -> list[str]:
    parts: list[str] = []
    cur: list[str] = []
    depth = 0
    for ch in body:
        if ch in "<([{":
            depth += 1
        elif ch in ">)]}":
            depth = max(0, depth - 1)
        if ch == "," and depth == 0:
            parts.append("".join(cur))
            cur = []
        else:
            cur.append(ch)
    if "".join(cur).strip():
        parts.append("".join(cur))
    return parts


def camel_case(name: str) -> str:
    head, *rest = name.split("_")
    return head + "".join(part.title() for part in rest)


def parse_fields(body: str, struct_attrs: str) -> list[Field]:
    rename_all = None
    match = re.search(r'rename_all\s*=\s*"([^"]+)"', struct_attrs)
    if match:
        rename_all = match.group(1)
    fields: list[Field] = []
    for chunk in split_top_level(body):
        chunk = chunk.strip()
        if not chunk:
            continue
        attrs: list[str] = []
        while True:
            attr = re.match(r"#\[[^\]]*\]\s*", chunk)
            if not attr:
                break
            attrs.append(attr.group(0))
            chunk = chunk[attr.end():]
        field = re.match(r"(?:pub(?:\([^)]*\))?\s+)?(\w+)\s*:\s*(.+)$", chunk, re.S)
        if not field:
            continue
        name = field.group(1)
        ty = field.group(2).strip()
        rename = None
        for attr in attrs:
            found = re.search(r'\brename\s*=\s*"([^"]+)"', attr)
            if found:
                rename = found.group(1)
        if rename is None and rename_all == "camelCase":
            rename = camel_case(name)
        default = any(re.search(r"\bdefault\b", attr) for attr in attrs) or "Option<" in ty
        fields.append(Field(rename or name, ty, default, name))
    return fields


def parse_models(text: str, path: str) -> list[Model]:
    text = strip_comments(text)
    models: list[Model] = []
    for match in STRUCT_RE.finditer(text):
        attrs, name = match.group(1), match.group(2)
        if "Deserialize" not in attrs:
            continue
        index = match.end()
        depth = 1
        while index < len(text) and depth:
            if text[index] == "{":
                depth += 1
            elif text[index] == "}":
                depth -= 1
            index += 1
        body = text[match.end(): index - 1]
        fields = parse_fields(body, attrs)
        if fields:
            models.append(Model(name, path, fields))
    return models


def normalize_type(ty: str) -> str:
    ty = re.sub(r"\s+", "", ty)
    ty = re.sub(r"&'?(?:static)?", "", ty)
    ty = ty.replace("chrono::", "").replace("serde_json::", "").replace("std::collections::", "")

    def unwrap(value: str, prefix: str) -> str | None:
        if value.startswith(prefix) and value.endswith(">"):
            depth = 0
            for i, ch in enumerate(value):
                if ch == "<":
                    depth += 1
                elif ch == ">":
                    depth -= 1
                    if depth == 0:
                        return value[len(prefix):i] if i == len(value) - 1 else None
        return None

    changed = True
    while changed:
        changed = False
        for prefix in ("Option<", "Vec<", "Box<", "Arc<"):
            inner = unwrap(ty, prefix)
            if inner is not None:
                ty = inner
                changed = True
        inner = unwrap(ty, "Cow<")
        if inner is not None:
            ty = inner.split(",")[-1].strip()
            changed = True
    if ty in ("String", "str") or ty.endswith("::String") or ty in ("Uuid", "uuid::Uuid"):
        return "string"
    if ty == "Value":
        return "json"
    if ty == "DateTime<Utc>":
        return "datetime"
    if ty in ("i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64", "usize", "isize"):
        return "int"
    if ty in ("f32", "f64"):
        return "float"
    if ty == "bool":
        return "bool"
    if ty.startswith(("BTreeMap<", "HashMap<", "Map<", "IndexMap<")):
        return "map"
    if ty.startswith("[") or ty.startswith("VecDeque<"):
        return "array"
    ty = ALIASES.get(ty, ty)
    return ty.lower()


def compatible(web_type: str, server_type: str, server_structs: set[str]) -> bool:
    web = normalize_type(web_type)
    server = normalize_type(server_type)
    if web == server:
        return True
    if web == "json" or server == "json":
        return True
    if web == "float" and server in ("float", "int"):
        return True
    if web == "array" and server == "array":
        return True
    if web == "map" and server == "map":
        return True
    # A server DateTime serializes as an RFC 3339 string; a web model may keep it as text.
    if web == "string" and server == "datetime":
        return True
    # Server enums and newtypes (ActionKind, Effect, NodeKind, Decimal, ...) serialize as
    # strings; the web models decode them as `String`. A server *struct* is an object, so a
    # field that changed from a scalar to a struct is a real type change and is refused.
    if web == "string" and re.fullmatch(r"[a-z0-9_:]+", server):
        return server not in server_structs
    return False


def collect(repo: pathlib.Path) -> tuple[list[Model], dict[str, list[Model]]]:
    web_models: list[Model] = []
    web_root = repo / WEB_ROOT
    for path in sorted(web_root.rglob("*.rs")):
        try:
            text = path.read_text(encoding="utf-8")
        except OSError:
            continue
        web_models.extend(parse_models(text, str(path.relative_to(repo))))
    server: dict[str, list[Model]] = {}
    for path in sorted((repo / SERVER_ROOT).rglob("*.rs")):
        rel = str(path.relative_to(repo))
        if "/tests/" in rel or "/e2e/" in rel:
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except OSError:
            continue
        for model in parse_models(text, rel):
            server.setdefault(model.name, []).append(model)
    return web_models, server


def check(repo: pathlib.Path, verbose: bool = False) -> tuple[list[str], int, int]:
    web_models, server = collect(repo)
    server_structs = {name.lower() for name in server}
    problems: list[str] = []
    matched = 0
    skipped = 0
    for model in web_models:
        if model.name in JSON_PROJECTIONS:
            skipped += 1
            if verbose:
                print(f"skip {model.name} ({model.path}): {JSON_PROJECTIONS[model.name]}")
            continue
        target = ALIASES.get(model.name, model.name)
        candidates = server.get(target, [])
        if not candidates:
            skipped += 1
            if verbose:
                print(f"skip {model.name} ({model.path}): no server struct named {target}")
            continue
        web_names = {field.serialized for field in model.fields}
        considered = []
        for candidate in candidates:
            server_names = {field.serialized for field in candidate.fields}
            overlap = len(web_names & server_names)
            if target != model.name or overlap >= max(1, len(web_names) // 2):
                considered.append((overlap, candidate))
        if not considered:
            skipped += 1
            if verbose:
                print(
                    f"skip {model.name} ({model.path}): no same-name server struct shares its fields"
                )
            continue
        matched += 1
        best: list[str] | None = None
        best_path = ""
        for _, candidate in sorted(considered, key=lambda item: -item[0]):
            by_name = {field.serialized: field for field in candidate.fields}
            gaps: list[str] = []
            for field in model.fields:
                server_field = by_name.get(field.serialized)
                if server_field is None:
                    gaps.append(f"missing on server: {field.serialized} ({field.ty})")
                elif not compatible(field.ty, server_field.ty, server_structs):
                    gaps.append(
                        f"type mismatch {field.serialized}: web {field.ty} "
                        f"vs server {server_field.ty}"
                    )
            if not gaps:
                best = []
                break
            if best is None or len(gaps) < len(best):
                best = gaps
                best_path = candidate.path
        if best:
            for gap in best:
                problems.append(f"{model.name} ({model.path}) vs {best_path}: {gap}")
    return problems, matched, skipped


def self_test() -> int:
    failures = 0

    def run_case(label: str, web: str, server: str, expect_ok: bool, must_mention: str = "") -> None:
        nonlocal failures
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "apps/web/src").mkdir(parents=True)
            (root / "crates/view/src").mkdir(parents=True)
            (root / "apps/web/src/models.rs").write_text(web, encoding="utf-8")
            (root / "crates/view/src/lib.rs").write_text(server, encoding="utf-8")
            problems, _, _ = check(root)
            ok = (not problems) == expect_ok
            if ok and must_mention:
                ok = any(must_mention in problem for problem in problems)
            print(f"{'ok' if ok else 'FAIL'}: {label}")
            if not ok:
                failures += 1
                print(f"    problems: {problems}")

    web_ok = '#[derive(Deserialize)]\npub struct Widget {\n    pub id: String,\n    pub count: i64,\n}\n'
    server_ok = (
        '#[derive(Serialize, Deserialize)]\npub struct Widget {\n'
        '    pub id: String,\n    pub count: i64,\n}\n'
    )
    run_case("a matching struct passes", web_ok, server_ok, True)
    run_case(
        "a renamed server field fails naming the missing field",
        web_ok,
        server_ok.replace("pub count: i64", "pub total: i64"),
        False,
        "missing on server: count",
    )
    run_case(
        "a changed server field type fails naming the field",
        web_ok,
        server_ok.replace("pub count: i64", "pub count: String"),
        False,
        "type mismatch count",
    )
    run_case(
        "an optional web field removed on the server still fails",
        '#[derive(Deserialize)]\npub struct Widget {\n    pub id: String,\n'
        '    #[serde(default)]\n    pub note: Option<String>,\n}\n',
        server_ok.replace("pub count: i64", "pub id: String"),
        False,
        "missing on server: note",
    )
    run_case(
        "a scalar field that became a server struct fails",
        web_ok,
        server_ok.replace("pub count: i64", "pub count: WidgetMeta")
        + '\n#[derive(Serialize)]\npub struct WidgetMeta {\n    pub n: i64,\n}\n',
        False,
        "type mismatch count",
    )
    run_case(
        "a server enum serialized as a string stays compatible",
        '#[derive(Deserialize)]\npub struct Widget {\n    pub kind: String,\n}\n',
        '#[derive(Serialize)]\npub struct Widget {\n    pub kind: WidgetKind,\n}\n'
        + '#[derive(Serialize)]\npub enum WidgetKind {\n    Small,\n    Large,\n}\n',
        True,
    )
    run_case(
        "a documented alias resolves a renamed view struct",
        '#[derive(Deserialize)]\npub struct ApprovalDecision {\n    pub decision: String,\n}\n',
        '#[derive(Serialize)]\npub struct ApprovalDecisionOut {\n    pub decision: String,\n}\n',
        True,
    )
    return 0 if failures == 0 else 1


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", default=".", help="repository root")
    parser.add_argument("--quiet", action="store_true", help="only print failures")
    parser.add_argument("--verbose", action="store_true", help="list skipped structs")
    parser.add_argument("--self-test", action="store_true", help="run fixture cases")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    repo = pathlib.Path(args.repo)
    if not (repo / WEB_ROOT).is_dir() or not (repo / SERVER_ROOT).is_dir():
        print(f"web wire models: cannot read {WEB_ROOT} or {SERVER_ROOT} under {repo}", file=sys.stderr)
        return 2
    problems, matched, skipped = check(repo, verbose=args.verbose)
    if problems:
        for problem in problems:
            print(f"web wire drift: {problem}")
        print(f"web wire models: {len(problems)} drift(s) across {matched} matched structs")
        return 1
    if not args.quiet:
        print(
            f"web wire models: {matched} struct(s) match the server view structs "
            f"({skipped} local/projection struct(s) skipped)"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
