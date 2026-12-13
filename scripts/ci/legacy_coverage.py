#!/usr/bin/env python3
"""Machine-checkable inventory of the legacy w2v application (conveyor#2474).

Static analysis only: the pinned legacy trees are read with ``ast`` and ``json``;
no legacy module is imported and no network or database is touched.

Snapshot schema: ``merqi.legacy-source/1``.

Usage:
    python3 -I scripts/ci/legacy_coverage.py
    python3 -I scripts/ci/legacy_coverage.py --check docs/plans/merqi/M5T/legacy-source.json
    python3 -I scripts/ci/legacy_coverage.py --repos <orch> <front> --out <path>

Notes on fields:
* ``provider_slots`` are the ``SlotUse`` names a stage handler declares in its
  ``provider_slots`` ClassVar (simple class inheritance is followed).
* ``timeout_seconds`` is the declared ``default_timeout_seconds`` (int when the
  reference resolves to a number, else the source text plus a ``parse_gaps`` row).
* ``pause_after`` is ``default_pause_after`` (the StageSpec field).
* ``compile_cut_stage`` / ``delivered_stage`` apply the DAGBlueprint fallback to
  ``terminal_artifact_stage`` documented in the legacy ``base.py``.
* ``frontend_surfaces`` rows are pages (route + file) and component/api modules
  (route null, file-based name). Test/harness files and ``test-support`` are not
  surfaces.
* ``e2e_variants[].flags`` are the keys set under ``run.config_overrides``.
"""

from __future__ import annotations

import argparse
import ast
import json
import subprocess
import sys
from datetime import date
from pathlib import Path

SCHEMA = "merqi.legacy-source/1"
COUNT_KEYS = (
    "project_types",
    "stages",
    "clients",
    "routes",
    "service_lab_slots",
    "frontend_surfaces",
    "qa_loops",
    "e2e_variants",
)
PINNED = {"w2v_orchestrator": "7826376", "w2v_frontend": "d737cb3"}
REPO_SLUG = {
    "w2v_orchestrator": "nonagenticai/w2v_orchestrator",
    "w2v_frontend": "nonagenticai/w2v_frontend",
}
HTTP_METHODS = {"get", "post", "put", "patch", "delete", "head", "options", "websocket", "api_route"}


class _Unset:
    pass


UNSET = _Unset()


def relpath(path: Path, root: Path) -> str:
    try:
        return path.relative_to(root).as_posix()
    except ValueError:
        return path.as_posix()


def parse_ast(path: Path, module: str, gaps: list[dict]) -> ast.Module | None:
    try:
        return ast.parse(path.read_text(encoding="utf-8"), filename=str(path))
    except (OSError, SyntaxError, UnicodeDecodeError) as exc:
        gaps.append({"name": path.name, "module": module, "reason": f"parse failed: {exc}"})
        return None


def dotted(node: ast.AST | None) -> str | None:
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        base = dotted(node.value)
        return f"{base}.{node.attr}" if base else node.attr
    return None


def eval_str(node: ast.AST | None, env: dict[str, object]) -> str | None:
    """Resolve a static string expression, or None when it is not static."""
    if node is None:
        return None
    if isinstance(node, ast.Constant):
        return node.value if isinstance(node.value, str) else None
    if isinstance(node, ast.Name):
        value = env.get(node.id)
        return value if isinstance(value, str) else None
    if isinstance(node, ast.Attribute):
        value = env.get(dotted(node))
        return value if isinstance(value, str) else None
    if isinstance(node, ast.JoinedStr):
        parts: list[str] = []
        for item in node.values:
            if isinstance(item, ast.Constant) and isinstance(item.value, str):
                parts.append(item.value)
            elif (
                isinstance(item, ast.FormattedValue)
                and item.conversion in (-1, 115)
                and item.format_spec is None
            ):
                value = eval_str(item.value, env)
                if value is None:
                    return None
                parts.append(value)
            else:
                return None
        return "".join(parts)
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Add):
        left = eval_str(node.left, env)
        right = eval_str(node.right, env)
        return left + right if left is not None and right is not None else None
    return None


def eval_str_list(node: ast.AST | None, env: dict[str, object]) -> tuple[list[str], list[str]]:
    """Return (resolved values, unresolved raw texts)."""
    if node is None or (isinstance(node, ast.Constant) and node.value is None):
        return [], []
    if isinstance(node, (ast.Tuple, ast.List)):
        values: list[str] = []
        raw: list[str] = []
        for element in node.elts:
            if isinstance(element, ast.Starred):
                text = ast.unparse(element)
                values.append(text)
                raw.append(text)
                continue
            value = eval_str(element, env)
            if value is None:
                text = ast.unparse(element)
                values.append(text)
                raw.append(text)
            else:
                values.append(value)
        return values, raw
    text = ast.unparse(node)
    return [text], [text]


def top_level_assigns(tree: ast.Module) -> dict[str, ast.expr]:
    result: dict[str, ast.expr] = {}
    for node in tree.body:
        if isinstance(node, ast.Assign):
            for target in node.targets:
                if isinstance(target, ast.Name):
                    result[target.id] = node.value
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name) and node.value is not None:
            result[node.target.id] = node.value
    return result


def import_map(tree: ast.Module) -> dict[str, tuple[str, str]]:
    result: dict[str, tuple[str, str]] = {}
    for node in tree.body:
        if isinstance(node, ast.ImportFrom) and node.module:
            for alias in node.names:
                result[alias.asname or alias.name] = (node.module, alias.name)
        elif isinstance(node, ast.Import):
            for alias in node.names:
                result[alias.asname or alias.name.split(".")[0]] = (alias.name, "")
    return result


class ConstEval:
    """Resolve simple numeric constants (literals, arithmetic, int()/float())."""

    def __init__(self, orchestrator: Path, gaps: list[dict]):
        self.root = orchestrator
        self.gaps = gaps
        self._trees: dict[Path, ast.Module | None] = {}
        self._assigns: dict[Path, dict[str, ast.expr]] = {}
        self._imports: dict[Path, dict[str, tuple[str, str]]] = {}

    def _tree(self, path: Path) -> ast.Module | None:
        if path not in self._trees:
            try:
                self._trees[path] = ast.parse(path.read_text(encoding="utf-8"))
            except (OSError, SyntaxError, UnicodeDecodeError):
                self._trees[path] = None
        return self._trees[path]

    def _module_path(self, module: str) -> Path | None:
        base = self.root / module.replace(".", "/")
        if base.with_suffix(".py").exists():
            return base.with_suffix(".py")
        if (base / "__init__.py").exists():
            return base / "__init__.py"
        return None

    def _assignments(self, path: Path) -> dict[str, ast.expr]:
        if path not in self._assigns:
            tree = self._tree(path)
            self._assigns[path] = top_level_assigns(tree) if tree else {}
            self._imports[path] = import_map(tree) if tree else {}
        return self._assigns[path]

    def _imports_for(self, path: Path) -> dict[str, tuple[str, str]]:
        self._assignments(path)
        return self._imports[path]

    def eval(self, node: ast.AST, path: Path, module: str, depth: int = 0, seen: frozenset[str] = frozenset()):
        if depth > 40:
            return UNSET
        if isinstance(node, ast.Constant) and isinstance(node.value, (int, float)) and not isinstance(node.value, bool):
            return node.value
        if isinstance(node, ast.Name):
            key = f"{path}:{node.id}"
            if node.id in self._assignments(path) and key not in seen:
                return self.eval(self._assignments(path)[node.id], path, module, depth + 1, seen | {key})
            imported = self._imports_for(path).get(node.id)
            if imported and imported[1]:
                other = self._module_path(imported[0])
                if other is not None:
                    other_module = relpath(other, self.root)
                    return self.eval(
                        ast.Name(id=imported[1], ctx=ast.Load()),
                        other,
                        other_module,
                        depth + 1,
                        seen | {key},
                    )
            return UNSET
        if isinstance(node, ast.BinOp):
            left = self.eval(node.left, path, module, depth + 1, seen)
            right = self.eval(node.right, path, module, depth + 1, seen)
            if left is UNSET or right is UNSET:
                return UNSET
            ops = {
                ast.Add: lambda a, b: a + b,
                ast.Sub: lambda a, b: a - b,
                ast.Mult: lambda a, b: a * b,
                ast.Div: lambda a, b: a / b,
                ast.FloorDiv: lambda a, b: a // b,
                ast.Mod: lambda a, b: a % b,
            }
            operation = ops.get(type(node.op))
            if operation is None:
                return UNSET
            try:
                return operation(left, right)
            except (ArithmeticError, TypeError):
                return UNSET
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, (ast.USub, ast.UAdd)):
            value = self.eval(node.operand, path, module, depth + 1, seen)
            if value is UNSET:
                return UNSET
            return -value if isinstance(node.op, ast.USub) else value
        if isinstance(node, ast.Call) and isinstance(node.func, (ast.Name, ast.Attribute)):
            function = dotted(node.func)
            if function in ("int", "float", "math.ceil", "math.floor", "ceil", "floor") and len(node.args) == 1:
                value = self.eval(node.args[0], path, module, depth + 1, seen)
                if value is not UNSET:
                    if function.endswith("ceil"):
                        import math

                        return math.ceil(value)
                    if function.endswith("floor"):
                        import math

                        return math.floor(value)
                    return int(value) if function == "int" else float(value)
            if function in ("max", "min") and node.args:
                values = [self.eval(arg, path, module, depth + 1, seen) for arg in node.args]
                if all(value is not UNSET for value in values):
                    return max(values) if function == "max" else min(values)
        return UNSET


def eval_slot_value(node: ast.AST, consts: dict[str, ast.expr], seen: frozenset[str] = frozenset()):
    """Return (slot names, unresolved raw texts) for a provider_slots value."""
    if isinstance(node, (ast.Tuple, ast.List)):
        values: list[str] = []
        raw: list[str] = []
        for element in node.elts:
            item_values, item_raw = eval_slot_value(element, consts, seen)
            values.extend(item_values)
            raw.extend(item_raw)
        return values, raw
    if isinstance(node, ast.Call) and (dotted(node.func) or "").split(".")[-1] == "SlotUse":
        if node.args:
            first = node.args[0]
            if isinstance(first, ast.Constant) and isinstance(first.value, str):
                return [first.value], []
        return [], [ast.unparse(node)]
    if isinstance(node, ast.Name) and node.id in consts and node.id not in seen:
        return eval_slot_value(consts[node.id], consts, seen | {node.id})
    return [], [ast.unparse(node)]


def scan_stage_classes(orchestrator: Path, gaps: list[dict]) -> dict[str, dict]:
    index: dict[str, dict] = {}
    root = orchestrator / "src/services/stages"
    for path in sorted(root.rglob("*.py")):
        module = relpath(path, orchestrator)
        tree = parse_ast(path, module, gaps)
        if tree is None:
            continue
        consts = top_level_assigns(tree)
        for node in ast.walk(tree):
            if not isinstance(node, ast.ClassDef):
                continue
            own: list[str] | None = None
            for item in node.body:
                value = None
                if isinstance(item, ast.AnnAssign) and isinstance(item.target, ast.Name) and item.target.id == "provider_slots":
                    value = item.value
                elif isinstance(item, ast.Assign) and any(
                    isinstance(target, ast.Name) and target.id == "provider_slots" for target in item.targets
                ):
                    value = item.value
                if value is not None:
                    slots, raw = eval_slot_value(value, consts)
                    own = list(dict.fromkeys(slots))
                    for text in raw:
                        gaps.append(
                            {
                                "name": f"{node.name}.provider_slots",
                                "module": module,
                                "reason": f"unresolved slot expression: {text}",
                            }
                        )
            if node.name in index:
                # Private helper classes (e.g. ``_Draw``) repeat across modules;
                # the first definition is kept. Handler classes are unique.
                continue
            index[node.name] = {
                "own": own,
                "bases": [dotted(base) for base in node.bases if dotted(base)],
                "module": module,
            }
    return index


def slots_for(classes: dict[str, dict], name: str, memo: dict[str, list[str]], stack: frozenset[str] = frozenset()) -> list[str] | None:
    if name in memo:
        return memo[name]
    if name not in classes:
        return None
    if name in stack:
        return None
    info = classes[name]
    if info["own"] is not None:
        memo[name] = info["own"]
        return memo[name]
    for base in info["bases"]:
        base_name = base.split(".")[-1]
        if base_name in classes:
            inherited = slots_for(classes, base_name, memo, stack | {name})
            if inherited is not None:
                memo[name] = inherited
                return inherited
    memo[name] = []
    return memo[name]


def resolve_factory(node: ast.AST | None, env: dict[str, object], factory_map: dict[str, str], classes: dict[str, dict], memo: dict[str, list[str]]):
    """Return (handler name, slots, resolved bool)."""
    if isinstance(node, ast.Call):
        factory = (dotted(node.func) or "").split(".")[-1]
        if factory in ("handler", "StageFactory") and node.args:
            raw_class = dotted(node.args[0])
            if raw_class is None:
                return ast.unparse(node), [], False
            resolved = env.get(raw_class, raw_class)
            if not isinstance(resolved, str):
                return ast.unparse(node), [], False
            slots = slots_for(classes, resolved, memo)
            return resolved, slots or [], slots is not None
        return ast.unparse(node), [], False
    if isinstance(node, ast.Name):
        if node.id in factory_map:
            resolved = factory_map[node.id]
            slots = slots_for(classes, resolved, memo)
            return resolved, slots or [], slots is not None
        value = env.get(node.id)
        if isinstance(value, str):
            slots = slots_for(classes, value, memo)
            return value, slots or [], slots is not None
        return node.id, [], False
    return ast.unparse(node) if node is not None else "", [], False


def parse_stage_spec(
    call: ast.Call,
    env: dict[str, object],
    classes: dict[str, dict],
    factory_map: dict[str, str],
    const_eval: ConstEval,
    module: str,
    source_path: Path,
    gaps: list[dict],
) -> dict:
    keywords = {keyword.arg: keyword.value for keyword in call.keywords if keyword.arg}
    name = eval_str(keywords.get("name"), env)
    if name is None:
        name = ast.unparse(keywords["name"]) if "name" in keywords else ast.unparse(call)
        gaps.append({"name": "stage:name", "module": module, "reason": f"unresolved stage name: {name}"})
    handler, slots, handler_ok = resolve_factory(
        keywords.get("handler_factory"), env, factory_map, classes, {}
    )
    if not handler_ok:
        gaps.append(
            {
                "name": name,
                "module": module,
                "reason": f"handler/provider_slots not statically resolvable: {ast.unparse(keywords.get('handler_factory')) if keywords.get('handler_factory') else '<missing>'}",
            }
        )
    depends_on, unresolved_deps = eval_str_list(keywords.get("depends_on"), env)
    for text in unresolved_deps:
        gaps.append({"name": name, "module": module, "reason": f"unresolved depends_on: {text}"})
    parallel_node = keywords.get("parallel_group")
    parallel_group: str | None
    if parallel_node is None or (isinstance(parallel_node, ast.Constant) and parallel_node.value is None):
        parallel_group = None
    else:
        parallel_group = eval_str(parallel_node, env)
        if parallel_group is None:
            parallel_group = ast.unparse(parallel_node)
            gaps.append(
                {"name": name, "module": module, "reason": f"unresolved parallel_group: {parallel_group}"}
            )
    pause_node = keywords.get("default_pause_after", keywords.get("pause_after"))
    pause_after = False
    if isinstance(pause_node, ast.Constant) and isinstance(pause_node.value, bool):
        pause_after = pause_node.value
    elif pause_node is not None:
        gaps.append(
            {"name": name, "module": module, "reason": f"unresolved pause_after: {ast.unparse(pause_node)}"}
        )
    timeout_node = keywords.get("default_timeout_seconds")
    timeout: int | float | str | None = None
    if timeout_node is not None:
        value = const_eval.eval(timeout_node, source_path, module)
        if value is UNSET:
            timeout = ast.unparse(timeout_node)
            gaps.append(
                {"name": name, "module": module, "reason": f"unresolved timeout_seconds: {timeout}"}
            )
        else:
            timeout = int(value) if isinstance(value, float) and value.is_integer() else value
    return {
        "name": name,
        "handler": handler,
        "provider_slots": slots,
        "depends_on": depends_on,
        "parallel_group": parallel_group,
        "pause_after": pause_after,
        "timeout_seconds": timeout,
    }


def parse_dag_call(
    call: ast.Call,
    env: dict[str, object],
    classes: dict[str, dict],
    factory_map: dict[str, str],
    const_eval: ConstEval,
    module: str,
    source_path: Path,
    gaps: list[dict],
) -> dict:
    keywords = {keyword.arg: keyword.value for keyword in call.keywords if keyword.arg}
    code = eval_str(keywords.get("project_type"), env)
    if code is None:
        code = ast.unparse(keywords["project_type"]) if "project_type" in keywords else module
        gaps.append({"name": "project_type", "module": module, "reason": f"unresolved type code: {code}"})
    stages_node = keywords.get("stages")
    stages: list[dict] = []
    if isinstance(stages_node, (ast.List, ast.Tuple)):
        for element in stages_node.elts:
            if isinstance(element, ast.Call) and (dotted(element.func) or "").endswith("StageSpec"):
                stages.append(
                    parse_stage_spec(element, env, classes, factory_map, const_eval, module, source_path, gaps)
                )
            else:
                text = ast.unparse(element)
                gaps.append({"name": "stages", "module": module, "reason": f"non-StageSpec stage entry: {text}"})
    else:
        gaps.append(
            {
                "name": "stages",
                "module": module,
                "reason": f"stages is not a static list: {ast.unparse(stages_node) if stages_node else '<missing>'}",
            }
        )
    terminal = eval_str(keywords.get("terminal_artifact_stage"), env)
    compile_cut = eval_str(keywords.get("compile_cut_stage"), env)
    delivered = eval_str(keywords.get("delivered_artifact_stage"), env)
    return {
        "code": code,
        "module": module,
        "stages": stages,
        "terminal_stage": terminal,
        "compile_cut_stage": compile_cut or terminal,
        "delivered_stage": delivered or terminal,
    }


def is_video_none_test(test: ast.AST) -> bool:
    return (
        isinstance(test, ast.Compare)
        and len(test.ops) == 1
        and isinstance(test.ops[0], ast.IsNot)
        and isinstance(test.left, ast.Attribute)
        and test.left.attr == "video"
        and isinstance(test.comparators[0], ast.Constant)
        and test.comparators[0].value is None
    )


def parse_audit_module(
    path: Path,
    module: str,
    tree: ast.Module,
    classes: dict[str, dict],
    factory_map: dict[str, str],
    const_eval: ConstEval,
    gaps: list[dict],
) -> list[dict]:
    families: list[dict] = []
    for node in tree.body:
        value = None
        if isinstance(node, ast.Assign) and any(
            isinstance(target, ast.Name) and target.id == "AUDIT_FAMILIES" for target in node.targets
        ):
            value = node.value
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name) and node.target.id == "AUDIT_FAMILIES":
            value = node.value
        if not isinstance(value, (ast.List, ast.Tuple)):
            continue
        for element in value.elts:
            if not (isinstance(element, ast.Call) and (dotted(element.func) or "").endswith("AuditFamily")):
                continue
            keywords = {keyword.arg: keyword.value for keyword in element.keywords if keyword.arg}
            code = eval_str(keywords.get("project_type"), {})
            if code is None:
                continue
            video = isinstance(keywords.get("video"), ast.Call)
            video_classes: dict[str, str] = {}
            if video:
                video_node = keywords["video"]
                for keyword in video_node.keywords:
                    if keyword.arg:
                        video_classes[keyword.arg] = dotted(keyword.value) or ""
            families.append(
                {
                    "code": code,
                    "video": video,
                    "scan_stage": dotted(keywords.get("scan_stage")) or "",
                    "video_classes": video_classes,
                }
            )
    function = next(
        (node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name == "build_audit_blueprint"),
        None,
    )
    if function is None:
        gaps.append({"name": "build_audit_blueprint", "module": module, "reason": "factory function not found"})
        return []
    entries: list[dict] = []
    for family in families:
        env: dict[str, object] = {
            "p": family["code"],
            "f.video": family["video"],
            "f.scan_stage": family["scan_stage"],
        }
        env.update({f"v.{key}": value for key, value in family["video_classes"].items()})
        stages: list[dict] = []

        def collect(list_node: ast.AST, include: bool) -> None:
            if not include or not isinstance(list_node, (ast.List, ast.Tuple)):
                return
            for element in list_node.elts:
                if isinstance(element, ast.Call) and (dotted(element.func) or "").endswith("StageSpec"):
                    stages.append(
                        parse_stage_spec(element, env, classes, factory_map, const_eval, module, path, gaps)
                    )
                else:
                    gaps.append(
                        {
                            "name": "stages",
                            "module": module,
                            "reason": f"non-StageSpec audit stage entry: {ast.unparse(element)}",
                        }
                    )

        def walk(statements: list[ast.stmt], include: bool) -> None:
            for statement in statements:
                if isinstance(statement, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                    continue
                if isinstance(statement, ast.If):
                    if is_video_none_test(statement.test):
                        walk(statement.body, include and bool(family["video"]))
                        walk(statement.orelse, include and not bool(family["video"]))
                    else:
                        walk(statement.body, include)
                        walk(statement.orelse, include)
                elif isinstance(statement, ast.Assign):
                    if not include:
                        continue
                    for target in statement.targets:
                        if not isinstance(target, ast.Name):
                            continue
                        if target.id == "stages" and isinstance(statement.value, (ast.List, ast.Tuple)):
                            collect(statement.value, include)
                            continue
                        value = eval_str(statement.value, env)
                        if value is not None:
                            env[target.id] = value
                        elif isinstance(statement.value, ast.Constant) and statement.value.value is None:
                            env[target.id] = None
                elif isinstance(statement, ast.AnnAssign) and isinstance(statement.target, ast.Name):
                    if not include:
                        continue
                    if isinstance(statement.value, ast.Constant) and statement.value.value is None:
                        env[statement.target.id] = None
                    else:
                        value = eval_str(statement.value, env)
                        if value is not None:
                            env[statement.target.id] = value
                elif isinstance(statement, ast.AugAssign) and isinstance(statement.target, ast.Name) and statement.target.id == "stages":
                    collect(statement.value, include)

        walk(function.body, True)
        terminal = env.get("terminal")
        entries.append(
            {
                "code": family["code"],
                "module": module,
                "stages": stages,
                "terminal_stage": terminal if isinstance(terminal, str) else None,
                "compile_cut_stage": terminal if isinstance(terminal, str) else None,
                "delivered_stage": terminal if isinstance(terminal, str) else None,
            }
        )
    return entries


def parse_factories(orchestrator: Path, gaps: list[dict]) -> dict[str, str]:
    path = orchestrator / "src/services/blueprints/_factories.py"
    module = relpath(path, orchestrator)
    tree = parse_ast(path, module, gaps)
    result: dict[str, str] = {}
    if tree is None:
        return result
    for name, value in top_level_assigns(tree).items():
        if isinstance(value, ast.Call) and (dotted(value.func) or "").split(".")[-1] == "StageFactory" and value.args:
            target = dotted(value.args[0])
            if target:
                result[name] = target
    return result


def parse_blueprints(orchestrator: Path, gaps: list[dict]) -> list[dict]:
    classes = scan_stage_classes(orchestrator, gaps)
    factory_map = parse_factories(orchestrator, gaps)
    const_eval = ConstEval(orchestrator, gaps)
    entries: list[dict] = []
    root = orchestrator / "src/services/blueprints"
    excluded = {"__init__.py", "base.py", "registry.py", "_factories.py"}
    for path in sorted(root.glob("*.py")):
        if path.name in excluded:
            continue
        module = relpath(path, orchestrator)
        tree = parse_ast(path, module, gaps)
        if tree is None:
            continue
        if path.name == "audit_family.py":
            entries.extend(parse_audit_module(path, module, tree, classes, factory_map, const_eval, gaps))
            continue
        found = False
        for node in tree.body:
            call = None
            if isinstance(node, ast.Assign) and isinstance(node.value, ast.Call):
                call = node.value
            elif isinstance(node, ast.AnnAssign) and isinstance(node.value, ast.Call):
                call = node.value
            elif isinstance(node, ast.Expr) and isinstance(node.value, ast.Call):
                call = node.value
            if call is not None and (dotted(call.func) or "").endswith("DAGBlueprint"):
                found = True
                entries.append(
                    parse_dag_call(call, {}, classes, factory_map, const_eval, module, path, gaps)
                )
        if not found:
            for node in ast.walk(tree):
                if isinstance(node, ast.Call) and (dotted(node.func) or "").endswith("DAGBlueprint"):
                    gaps.append(
                        {
                            "name": "DAGBlueprint",
                            "module": module,
                            "reason": "blueprint built outside module level; not statically expanded",
                        }
                    )
                    break
    entries.sort(key=lambda entry: entry["code"])
    return entries


def parse_clients(orchestrator: Path) -> list[dict]:
    rows: list[dict] = []
    root = orchestrator / "src/clients"
    for path in sorted(root.rglob("*.py")):
        if path.name == "__init__.py":
            continue
        inner = path.relative_to(root).with_suffix("")
        rows.append({"name": ".".join(inner.parts), "module": relpath(path, orchestrator)})
    rows.sort(key=lambda row: row["module"])
    return rows


def parse_routes(orchestrator: Path, gaps: list[dict]) -> list[dict]:
    rows: list[dict] = []
    root = orchestrator / "src/api/routes"
    for path in sorted(root.rglob("*.py")):
        if path.name == "__init__.py":
            continue
        module = relpath(path, orchestrator)
        tree = parse_ast(path, module, gaps)
        if tree is None:
            continue
        prefixes: dict[str, str | None] = {}
        for node in tree.body:
            if isinstance(node, ast.Assign) and len(node.targets) == 1 and isinstance(node.targets[0], ast.Name):
                target, value = node.targets[0].id, node.value
            elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
                target, value = node.target.id, node.value
            else:
                continue
            if isinstance(value, ast.Call) and (dotted(value.func) or "").split(".")[-1] == "APIRouter":
                prefix_node = next((keyword.value for keyword in value.keywords if keyword.arg == "prefix"), None)
                prefixes[target] = eval_str(prefix_node, {}) if prefix_node is not None else None
        paths: list[str] = []
        saw_decorator = False
        unresolved = False
        for node in ast.walk(tree):
            if not isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
                continue
            for decorator in node.decorator_list:
                if not isinstance(decorator, ast.Call) or not isinstance(decorator.func, ast.Attribute):
                    continue
                if decorator.func.attr not in HTTP_METHODS:
                    continue
                saw_decorator = True
                route_path = None
                if decorator.args and isinstance(decorator.args[0], ast.Constant) and isinstance(decorator.args[0].value, str):
                    route_path = decorator.args[0].value
                if route_path is None:
                    unresolved = True
                    continue
                prefix = prefixes.get(dotted(decorator.func.value) or "")
                if prefix:
                    if route_path in ("", "/"):
                        full = prefix
                    else:
                        full = prefix.rstrip("/") + "/" + route_path.lstrip("/")
                else:
                    full = route_path or "/"
                paths.append(full)
        if not saw_decorator:
            continue
        if unresolved:
            fallback = module[:-3] if module.endswith(".py") else module
            paths.append(fallback)
            gaps.append(
                {
                    "name": "route",
                    "module": module,
                    "reason": "non-static decorator path; module name recorded instead",
                }
            )
        rows.append({"module": module, "paths": sorted(dict.fromkeys(paths))})
    rows.sort(key=lambda row: row["module"])
    return rows


def parse_service_lab_slots(orchestrator: Path, gaps: list[dict]) -> list[str]:
    path = orchestrator / "src/services/service_lab/invoker.py"
    module = relpath(path, orchestrator)
    tree = parse_ast(path, module, gaps)
    if tree is None:
        return []
    assigns = top_level_assigns(tree)
    node = assigns.get("SLOTS")
    if isinstance(node, (ast.Tuple, ast.List)):
        values = [
            element.value
            for element in node.elts
            if isinstance(element, ast.Constant) and isinstance(element.value, str)
        ]
        if len(values) == len(node.elts):
            return values
    gaps.append({"name": "SLOTS", "module": module, "reason": "SLOTS is not a static tuple of strings"})
    return []


def parse_qa_loops(orchestrator: Path) -> list[dict]:
    rows: list[dict] = []
    services = orchestrator / "src/services"
    for path in sorted((services / "evaluation").rglob("*.py")):
        if path.name == "__init__.py":
            continue
        inner = path.relative_to(services).with_suffix("")
        rows.append(
            {"name": "/".join(inner.parts), "module": relpath(path, orchestrator)}
        )
    for path in sorted((services / "stages").rglob("qa.py")):
        inner = path.relative_to(services).with_suffix("")
        rows.append(
            {"name": "/".join(inner.parts), "module": relpath(path, orchestrator)}
        )
    rows.sort(key=lambda row: row["module"])
    return rows


def parse_e2e_variants(orchestrator: Path, gaps: list[dict]) -> list[dict]:
    rows: list[dict] = []
    root = orchestrator / "scripts/e2e_scenarios"
    for path in sorted(root.glob("*.json")):
        flags: list[str] = []
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            gaps.append({"name": path.stem, "module": relpath(path, orchestrator), "reason": f"invalid JSON: {exc}"})
            data = None
        if isinstance(data, dict):
            run = data.get("run")
            overrides = run.get("config_overrides") if isinstance(run, dict) else None
            if isinstance(overrides, dict):
                flags = sorted(overrides)
        rows.append({"name": path.stem, "flags": flags})
    return rows


def is_test_surface(path: Path) -> bool:
    name = path.name
    return ".test." in name or ".harness." in name or "test-support" in path.parts


def parse_frontend(frontend: Path) -> list[dict]:
    rows: list[dict] = []
    routes_root = frontend / "src/routes"
    for path in sorted(routes_root.rglob("+page.svelte")):
        inner = path.relative_to(routes_root)
        parts = [part for part in inner.parts[:-1] if not (part.startswith("(") and part.endswith(")"))]
        route = "/" + "/".join(parts) if parts else "/"
        rows.append({"route": route, "file": relpath(path, frontend)})
    for path in sorted((frontend / "src/lib/components").rglob("*")):
        if path.is_file() and path.suffix in (".svelte", ".ts") and not is_test_surface(path):
            rows.append({"route": None, "file": relpath(path, frontend)})
    for parent in (frontend / "src/lib/api", frontend / "src/lib"):
        for path in sorted(parent.glob("*.ts")):
            if not is_test_surface(path):
                rows.append({"route": None, "file": relpath(path, frontend)})
    unique: dict[str, dict] = {}
    for row in rows:
        unique.setdefault(row["file"], row)
    return [unique[file] for file in sorted(unique)]


def git_head(root: Path) -> str:
    result = subprocess.run(
        ["git", "-C", str(root), "rev-parse", "HEAD"],
        capture_output=True,
        text=True,
        check=True,
    )
    return result.stdout.strip()


def build(orchestrator: Path, frontend: Path) -> dict:
    gaps: list[dict] = []
    project_types = parse_blueprints(orchestrator, gaps)
    clients = parse_clients(orchestrator)
    routes = parse_routes(orchestrator, gaps)
    slots = parse_service_lab_slots(orchestrator, gaps)
    qa_loops = parse_qa_loops(orchestrator)
    e2e_variants = parse_e2e_variants(orchestrator, gaps)
    frontend_surfaces = parse_frontend(frontend)
    sources = []
    for key, root in (("w2v_orchestrator", orchestrator), ("w2v_frontend", frontend)):
        head = git_head(root)
        sources.append(
            {
                "repo": REPO_SLUG[key],
                "ref": PINNED[key],
                "hash": head,
                "head_matches_ref": head.startswith(PINNED[key]),
            }
        )
    counts = {
        "project_types": len(project_types),
        "stages": sum(len(entry["stages"]) for entry in project_types),
        "clients": len(clients),
        "routes": len(routes),
        "service_lab_slots": len(slots),
        "frontend_surfaces": len(frontend_surfaces),
        "qa_loops": len(qa_loops),
        "e2e_variants": len(e2e_variants),
    }
    deduped: dict[tuple[str, str, str], dict] = {}
    for gap in gaps:
        deduped.setdefault((gap["module"], gap["name"], gap["reason"]), gap)
    parse_gaps = [deduped[key] for key in sorted(deduped)]
    return {
        "schema": SCHEMA,
        "measured_at": date.today().isoformat(),
        "sources": sources,
        "project_types": project_types,
        "clients": clients,
        "routes": routes,
        "service_lab_slots": slots,
        "frontend_surfaces": frontend_surfaces,
        "qa_loops": qa_loops,
        "e2e_variants": e2e_variants,
        "counts": counts,
        "parse_gaps": parse_gaps,
    }


def _fail(row: object) -> int:
    print(json.dumps(row, sort_keys=True, ensure_ascii=False))
    return 1


def check(snapshot_path: Path) -> int:
    try:
        data = json.loads(snapshot_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        return _fail({"check": "load", "path": str(snapshot_path), "error": str(exc)})
    if not isinstance(data, dict):
        return _fail({"check": "schema", "row": data})
    if data.get("schema") != SCHEMA:
        return _fail({"check": "schema", "expected": SCHEMA, "actual": data.get("schema")})
    measured = data.get("measured_at")
    if not (
        isinstance(measured, str)
        and len(measured) == 10
        and measured[4] == "-"
        and measured[7] == "-"
        and measured.replace("-", "").isdigit()
    ):
        return _fail({"check": "measured_at", "actual": measured})
    sources = data.get("sources")
    if not isinstance(sources, list) or not sources:
        return _fail({"check": "sources", "row": sources})
    for row in sources:
        if not isinstance(row, dict):
            return _fail({"check": "sources.row", "row": row})
        for key in ("repo", "ref", "hash"):
            if not isinstance(row.get(key), str) or not row[key]:
                return _fail({"check": "sources.row", "row": row})
        if not isinstance(row.get("head_matches_ref"), bool):
            return _fail({"check": "sources.row", "row": row})
        if row["head_matches_ref"] != row["hash"].startswith(row["ref"]):
            return _fail({"check": "sources.head_matches_ref", "row": row})
    project_types = data.get("project_types")
    if not isinstance(project_types, list) or not project_types:
        return _fail({"check": "project_types", "row": project_types})
    codes: set[str] = set()
    total_stages = 0
    for entry in project_types:
        if not isinstance(entry, dict):
            return _fail({"check": "project_types.row", "row": entry})
        code = entry.get("code")
        if not isinstance(code, str) or not code:
            return _fail({"check": "project_types.code", "row": entry})
        if code in codes:
            return _fail({"check": "project_types.duplicate_code", "row": entry})
        codes.add(code)
        if not isinstance(entry.get("module"), str) or not entry["module"]:
            return _fail({"check": "project_types.module", "row": entry})
        stages = entry.get("stages")
        if not isinstance(stages, list) or not stages:
            return _fail({"check": "project_types.stages", "row": entry})
        names: set[str] = set()
        for stage in stages:
            if not isinstance(stage, dict):
                return _fail({"check": "stage.row", "row": stage})
            required = ("name", "handler", "provider_slots", "depends_on", "parallel_group", "pause_after")
            for key in required:
                if key not in stage:
                    return _fail({"check": "stage.missing_key", "key": key, "row": stage})
            name = stage["name"]
            if not isinstance(name, str) or not name:
                return _fail({"check": "stage.name", "row": stage})
            if name in names:
                return _fail({"check": "stage.duplicate_name", "row": stage})
            names.add(name)
            if not isinstance(stage["handler"], str):
                return _fail({"check": "stage.handler", "row": stage})
            for key in ("provider_slots", "depends_on"):
                if not isinstance(stage[key], list) or not all(isinstance(item, str) for item in stage[key]):
                    return _fail({"check": f"stage.{key}", "row": stage})
            if stage["parallel_group"] is not None and not isinstance(stage["parallel_group"], str):
                return _fail({"check": "stage.parallel_group", "row": stage})
            if not isinstance(stage["pause_after"], bool):
                return _fail({"check": "stage.pause_after", "row": stage})
            if "timeout_seconds" in stage and not isinstance(
                stage["timeout_seconds"], (int, float, str, type(None))
            ):
                return _fail({"check": "stage.timeout_seconds", "row": stage})
        for stage in stages:
            for dependency in stage["depends_on"]:
                if dependency not in names:
                    return _fail({"check": "stage.unknown_dependency", "row": stage})
        for key in ("terminal_stage", "compile_cut_stage", "delivered_stage"):
            target = entry.get(key)
            if target is not None and (not isinstance(target, str) or target not in names):
                return _fail({"check": f"project_types.{key}", "row": entry})
        total_stages += len(stages)
    list_checks = {
        "clients": ("name", "module"),
        "routes": ("module", "paths"),
        "frontend_surfaces": ("route", "file"),
        "qa_loops": ("name", "module"),
        "e2e_variants": ("name", "flags"),
    }
    for key, keys in list_checks.items():
        rows = data.get(key)
        if not isinstance(rows, list):
            return _fail({"check": key, "row": rows})
        seen: set[str] = set()
        for row in rows:
            if not isinstance(row, dict):
                return _fail({"check": f"{key}.row", "row": row})
            for field in keys:
                if field not in row:
                    return _fail({"check": f"{key}.missing_key", "key": field, "row": row})
            if key == "routes":
                paths = row["paths"]
                if not isinstance(paths, list) or not paths or not all(isinstance(p, str) and p for p in paths):
                    return _fail({"check": "routes.paths", "row": row})
                identity = row["module"]
            elif key == "frontend_surfaces":
                if row["route"] is not None and not isinstance(row["route"], str):
                    return _fail({"check": "frontend_surfaces.route", "row": row})
                if not isinstance(row["file"], str) or not row["file"]:
                    return _fail({"check": "frontend_surfaces.file", "row": row})
                identity = row["file"]
            elif key == "e2e_variants":
                if not isinstance(row["flags"], list) or not all(isinstance(f, str) for f in row["flags"]):
                    return _fail({"check": "e2e_variants.flags", "row": row})
                identity = row["name"]
            else:
                if not isinstance(row["name"], str) or not row["name"] or not isinstance(row["module"], str) or not row["module"]:
                    return _fail({"check": f"{key}.row", "row": row})
                identity = row["module"]
            if identity in seen:
                return _fail({"check": f"{key}.duplicate", "row": row})
            seen.add(identity)
    slots = data.get("service_lab_slots")
    if not isinstance(slots, list) or not all(isinstance(slot, str) and slot for slot in slots):
        return _fail({"check": "service_lab_slots", "row": slots})
    if len(set(slots)) != len(slots):
        return _fail({"check": "service_lab_slots.duplicate", "row": slots})
    parse_gaps = data.get("parse_gaps")
    if not isinstance(parse_gaps, list):
        return _fail({"check": "parse_gaps", "row": parse_gaps})
    for row in parse_gaps:
        if not isinstance(row, dict) or not all(isinstance(row.get(key), str) and row.get(key) for key in ("name", "module", "reason")):
            return _fail({"check": "parse_gaps.row", "row": row})
    counts = data.get("counts")
    if not isinstance(counts, dict) or set(counts) != set(COUNT_KEYS):
        return _fail({"check": "counts.keys", "row": counts})
    actual = {
        "project_types": len(project_types),
        "stages": total_stages,
        "clients": len(data["clients"]),
        "routes": len(data["routes"]),
        "service_lab_slots": len(slots),
        "frontend_surfaces": len(data["frontend_surfaces"]),
        "qa_loops": len(data["qa_loops"]),
        "e2e_variants": len(data["e2e_variants"]),
    }
    for key in COUNT_KEYS:
        if counts.get(key) != actual[key]:
            return _fail({"check": "counts.mismatch", "key": key, "expected": actual[key], "actual": counts.get(key)})
    print("ok " + json.dumps(counts, sort_keys=True))
    return 0


def default_repos() -> tuple[Path, Path]:
    base = Path.home() / "Movies/nonagenticai"
    return base / "w2v_orchestrator", base / "w2v_frontend"


def default_out() -> Path:
    return Path(__file__).resolve().parents[2] / "docs/plans/merqi/M5T/legacy-source.json"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Build/check the legacy w2v coverage snapshot.")
    parser.add_argument("--check", metavar="SNAPSHOT", help="validate a snapshot and exit")
    parser.add_argument("--repos", nargs=2, metavar=("ORCHESTRATOR", "FRONTEND"), help="override source roots")
    parser.add_argument("--out", metavar="PATH", help="override output path")
    args = parser.parse_args(argv)
    if args.check:
        return check(Path(args.check))
    if args.repos:
        orchestrator, frontend = (Path(item) for item in args.repos)
    else:
        orchestrator, frontend = default_repos()
    out = Path(args.out) if args.out else default_out()
    snapshot = build(orchestrator, frontend)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(snapshot, sort_keys=True, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"wrote {out} {json.dumps(snapshot['counts'], sort_keys=True)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

# @verify=COV.P1.1 the snapshot enumerates all 16 types and every stage
