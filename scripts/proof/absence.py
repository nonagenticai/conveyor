#!/usr/bin/env python3
"""Contract-derived absence probe for UNIMPLEMENTED scenarios (#2675, #2720).

Usage:
  python3 scripts/proof/absence.py <verify>
  python3 scripts/proof/absence.py --all

Everyprobe is derived from the compiled contract (`proof/contracts/contracts.json`): the action
the contract invokes, the fields/preconditions it requires and the named verification target.
Nothing here names a source file or a field by hand; the handler is located by the action id in
the action registry/source (`name = "<action>"`) and the probe reads its input struct and body.

Two shapes:

* **absent family** — no bound action exists in `docs/design/data/actions.json`: the probe checks
  that no listed action is registered, no literal for it appears in any crate source, and the
  named verification test file does not exist.
* **partial surface** — the bound action exists but the contract's required capability may not:
  * when the contract names required `fields` (e.g. `contract_metadata_missing`), the handler's
    input struct is read and the probe requires the fields to be present for the capability to
    exist; a missing field is the absence;
  * otherwise the precondition concepts (e.g. `lead_unconsented_contact` → `consent`) are looked
    for in the handler source and its flattened input structs; their presence means the
    capability exists.

Exit 0 with `ABSENT <verify>:` when the absence reproduces; exit 1 with `PRESENT/STALE
<verify>:` when the missing capability now exists (so the classification must be re-audited).
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONTRACTS = ROOT / "proof/contracts/contracts.json"
CLASSIFICATION = ROOT / "proof/classification.json"


def registry(root: Path = ROOT) -> list[str]:
    return sorted(
        json.loads((root / "docs/design/data/actions.json").read_text(encoding="utf-8"))[
            "actions"
        ]
    )


def load_contracts(root: Path = ROOT) -> dict[str, dict]:
    path = root / "proof/contracts/contracts.json"
    if not path.is_file():
        return {}
    document = json.loads(path.read_text(encoding="utf-8"))
    return {contract["verify"]: contract for contract in document.get("contracts", [])}


def contract_actions(contract: dict) -> list[str]:
    actions = contract.get("actions")
    if isinstance(actions, list) and actions:
        return [str(action) for action in actions]
    action = contract.get("action")
    return [str(action)] if action else []


def source_files(root: Path = ROOT) -> list[Path]:
    """Every Rust source file under any crate's `src/` (the whole workspace)."""
    found: list[Path] = []
    crates = root / "crates"
    if crates.is_dir():
        for crate in sorted(crates.iterdir()):
            src = crate / "src"
            if src.is_dir():
                found.extend(sorted(src.rglob("*.rs")))
    return found


def action_literals(names: list[str], root: Path = ROOT) -> list[str]:
    hits: list[str] = []
    if not names:
        return hits
    pattern = re.compile(
        r"(?<![A-Za-z0-9_.])(" + "|".join(re.escape(name) for name in names) + r")(?![A-Za-z0-9_.])"
    )
    for path in source_files(root):
        for line_no, line in enumerate(
            path.read_text(encoding="utf-8", errors="ignore").splitlines(), 1
        ):
            if pattern.search(line):
                hits.append(f"{path.relative_to(root)}:{line_no}: {line.strip()[:120]}")
    return hits


def named_test_file(contract: dict) -> tuple[str | None, str | None]:
    verification = contract.get("verification", "")
    match = re.search(
        r"`?([A-Za-z0-9_./-]+/tests/[A-Za-z0-9_./-]+\.rs)(?:::([A-Za-z0-9_]+))?", verification
    )
    if not match:
        return None, None
    return match.group(1), match.group(2)


def _brace_block(text: str, open_index: int) -> str:
    depth = 0
    for index in range(open_index, len(text)):
        char = text[index]
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return text[open_index : index + 1]
    return text[open_index:]


def _struct_block(text: str, name: str) -> str | None:
    match = re.search(rf"pub struct {re.escape(name)}\s*\{{", text)
    if not match:
        return None
    return _brace_block(text, match.end() - 1)


def _flattened_struct(name: str, root: Path = ROOT, seen: set[str] | None = None) -> str:
    """The struct definition plus any `#[serde(flatten)]` member structs it embeds."""
    seen = seen or set()
    if name in seen:
        return ""
    seen.add(name)
    for path in source_files(root):
        text = path.read_text(encoding="utf-8", errors="ignore")
        block = _struct_block(text, name)
        if block is None:
            continue
        parts = [block]
        for inner in re.findall(r"#\[serde\(flatten\)\]\s*(?:#\[[^\]]*\]\s*)*pub\s+\w+\s*:\s*(\w+)", block):
            parts.append(_flattened_struct(inner, root, seen))
        return "\n".join(parts)
    return ""


def handler_source(action: str, root: Path = ROOT) -> dict | None:
    """Locate the handler declared for an action id: file, function body, input struct name."""
    marker = f'name = "{action}"'
    for path in source_files(root):
        text = path.read_text(encoding="utf-8", errors="ignore")
        index = text.find(marker)
        if index == -1:
            continue
        tail = text[index:]
        fn_match = re.search(r"async fn\s+([A-Za-z0-9_]+)\s*\(([^)]*)\)", tail)
        if not fn_match:
            continue
        fn_name = fn_match.group(1)
        params = fn_match.group(2)
        input_match = re.search(r"input\s*:\s*([A-Za-z0-9_]+)", params)
        input_type = input_match.group(1) if input_match else None
        open_index = text.find("{", index + fn_match.end())
        body = _brace_block(text, open_index) if open_index != -1 else ""
        struct_text = _flattened_struct(input_type, root) if input_type else ""
        return {
            "path": path,
            "file_text": text,
            "fn_name": fn_name,
            "body": body,
            "input_type": input_type,
            "struct_text": struct_text,
        }
    return None


def parse_fields(contract: dict) -> list[str]:
    fields: list[str] = []
    for clause in list(contract.get("given", [])) + list(contract.get("then", [])):
        args = clause.get("args", {}) or {}
        if isinstance(args.get("fields"), list):
            fields.extend(str(value) for value in args["fields"])
        elif isinstance(args.get("field"), str):
            fields.append(args["field"])
    seen: list[str] = []
    for field in fields:
        if field not in seen:
            seen.append(field)
    return seen


STOPWORDS = {
    "a", "an", "the", "and", "or", "of", "in", "on", "to", "for", "is", "are", "be", "no",
    "not", "any", "missing", "other", "with", "from", "by", "at", "as", "its", "that", "this",
    "has", "have", "been", "required", "valid", "same",
}


def _stems(word: str) -> set[str]:
    stems = {word}
    if word.startswith(("un", "non")) and len(word) > 4:
        stems.add(word[2:])
    for suffix in ("ed", "ing", "s"):
        if word.endswith(suffix) and len(word) - len(suffix) >= 4:
            base = word[: -len(suffix)]
            stems.add(base)
            if base.startswith(("un", "non")) and len(base) > 4:
                stems.add(base[2:])
    return {stem for stem in stems if len(stem) >= 4}


def concept_tokens(contract: dict) -> list[str]:
    action_words = set(re.split(r"[._]", " ".join(contract_actions(contract)).replace(".", "_")))
    tokens: list[str] = []
    for clause in contract.get("given", []):
        name = str(clause.get("name", ""))
        for word in re.split(r"[^a-z0-9]+", name.lower()):
            if not word or word in STOPWORDS or word in action_words:
                continue
            for stem in sorted(_stems(word)):
                if stem not in tokens and stem not in action_words:
                    tokens.append(stem)
    return tokens


def word_present(word: str, text: str) -> bool:
    return re.search(rf"\b{re.escape(word)}\b", text) is not None


def check_absent_actions(verify: str, contract: dict, root: Path = ROOT) -> tuple[int, list[str]]:
    actions = contract_actions(contract)
    actions_registry = registry(root)
    problems: list[str] = []
    present = sorted(name for name in actions_registry if name in actions)
    if present:
        problems.append(f"actions present in actions.json: {present}")
    literals = action_literals(actions, root)
    if literals:
        problems.append("action literals in source: " + "; ".join(literals[:5]))
    test_file, test_fn = named_test_file(contract)
    if test_file and (root / test_file).exists():
        text = (root / test_file).read_text(encoding="utf-8", errors="ignore")
        if test_fn is None or word_present(test_fn, text):
            problems.append(f"verification test exists: {test_file}" + (f"::{test_fn}" if test_fn else ""))
    if problems:
        print(f"PRESENT/STALE {verify}: " + " | ".join(problems))
        return 1, problems
    print(
        f"ABSENT {verify}: no action in {actions} exists in docs/design/data/actions.json or "
        f"crates source; verification test {test_file or '(none named)'} does not exist"
    )
    return 0, []


def check_partial_surface(verify: str, contract: dict, present: list[str], root: Path = ROOT) -> tuple[int, list[str]]:
    action = present[0]
    handler = handler_source(action, root)
    if handler is None:
        print(f"PRESENT/STALE {verify}: action {action} is registered but no handler was located")
        return 1, [f"handler for {action} not found"]
    problems: list[str] = []
    fields = parse_fields(contract)
    if fields:
        struct_name = handler["input_type"] or "input"
        missing = [field for field in fields if not word_present(field, handler["struct_text"])]
        if missing:
            print(
                f"ABSENT {verify}: {action} input {struct_name} has no {', '.join(missing)} "
                f"field(s); the contract's required metadata/refusal is unimplemented"
            )
            return 0, []
        problems.append(
            f"{action} input {struct_name} now carries the required fields: {', '.join(fields)}"
        )
    else:
        tokens = concept_tokens(contract)
        haystack = (
            handler["body"]
            + "\n"
            + handler["struct_text"]
            + "\n"
            + handler["file_text"]
        ).lower()
        found = [token for token in tokens if token.lower() in haystack]
        if found:
            problems.append(
                f"{action} handler source now mentions the contract precondition concept(s): "
                + ", ".join(found)
            )
        elif not tokens:
            problems.append(f"contract {verify} names no derivable precondition concept to probe")
        else:
            print(
                f"ABSENT {verify}: handler for {action} in "
                f"{handler['path'].relative_to(root)} has no "
                f"{'/'.join(tokens)} gate for the contract's precondition "
                f"({', '.join(c.get('name', '') for c in contract.get('given', []))})"
            )
            return 0, []
    test_file, test_fn = named_test_file(contract)
    if test_file and (root / test_file).exists():
        text = (root / test_file).read_text(encoding="utf-8", errors="ignore")
        if test_fn is None or word_present(test_fn, text):
            problems.append(f"verification test exists: {test_file}" + (f"::{test_fn}" if test_fn else ""))
    if problems:
        print(f"PRESENT/STALE {verify}: " + " | ".join(problems))
        return 1, problems
    print(f"ABSENT {verify}: no capability found for {action}")
    return 0, []


def check_one(verify: str, contract: dict | None, root: Path = ROOT) -> tuple[int, list[str]]:
    if contract is None:
        print(f"PRESENT/STALE {verify}: no compiled contract to derive absence from")
        return 1, ["no contract"]
    actions = contract_actions(contract)
    actions_registry = registry(root)
    present = [action for action in actions if action in actions_registry]
    if not present:
        return check_absent_actions(verify, contract, root)
    return check_partial_surface(verify, contract, present, root)


def probe_list() -> list[str]:
    """The probes to run: derived from the contracts/classification, never from evidence keys."""
    contracts = load_contracts()
    actions_registry = set(registry())
    absent = sorted(
        verify
        for verify, contract in contracts.items()
        if not any(action in actions_registry for action in contract_actions(contract))
    )
    if CLASSIFICATION.is_file():
        document = json.loads(CLASSIFICATION.read_text(encoding="utf-8"))
        return sorted(
            row["verify"]
            for row in document.get("scenarios", [])
            if row.get("status") == "unimplemented"
        )
    return absent


def main(argv: list[str]) -> int:
    contracts = load_contracts()
    if len(argv) == 2 and argv[1] == "--all":
        verifies = probe_list()
    elif len(argv) == 2:
        verifies = [argv[1]]
    else:
        print(__doc__, file=sys.stderr)
        return 2
    rc = 0
    for verify in verifies:
        code, _ = check_one(verify, contracts.get(verify))
        if code != 0:
            rc = 1
    return rc


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
