#!/usr/bin/env python3
"""Measure whether clearer option texts make the decision model surer of a project type.

conveyor#4714. The texts under `criteria` in crates/actions/src/type_question/wording.json are a
proposal; nothing publishes them. This script asks the decision model about the same ideas with
today's texts and with the proposed ones, and prints how often it is right and how sure it is.

  python3 scripts/measure-type-options.py                   list what would be asked (no calls)
  python3 scripts/measure-type-options.py --self-test       check the ideas and requests (no calls)
  LAYA_TOKEN=... python3 scripts/measure-type-options.py --live --base-url URL [--threshold 0.7]

Only `--live` makes calls: one per idea and variant. It reads nothing from and writes nothing to
conveyor. The request is the one crates/actions/src/ladder/laya.rs builds. The token is read from
the environment only. Standard library only.
"""

from __future__ import annotations

import argparse
import json
import os
import sys
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORDING = ROOT / "crates/actions/src/type_question/wording.json"
POLICIES = ROOT / "seed/decision-policies.json"
QUESTION = "Which project type fits this intent?"

# (idea, the type a person would choose)
IDEAS = [
    ("A small web page where a household can keep one shared shopping list", "delivery"),
    ("An app that reminds my mother to take her medicine", "delivery"),
    ("I want customers to be able to book a table online", "delivery"),
    ("Our volunteers need a tool to swap shifts with each other", "delivery"),
    ("Add an export button to the invoice page so the accountant gets a spreadsheet", "delivery"),
    ("Een website voor onze buurtmoestuin met een agenda", "delivery"),
    ("It takes us nine days to answer a complaint and that has to become two", "improvement"),
    ("Too many orders are packed wrong; find the cause and halve the mistakes", "improvement"),
    ("Make our monthly closing go faster, step by step", "improvement"),
    ("The web shop went down twice this week; keep it running and write down what to do", "operations"),
    ("Move our mail server to the new machine without losing messages", "operations"),
    ("Someone must watch the nightly backups and act when they fail", "operations"),
    ("Find out which heat pumps suit houses from before 1940, with sources", "research"),
    ("What does the evidence say about four-day working weeks?", "research"),
    ("Compare how five cities handle bicycle parking", "research"),
    ("Describe how our systems fit together now and how they should in three years", "architecture"),
    ("Set out the target landscape for all our customer data", "architecture"),
    ("Conveyor should be able to ask a person a question when it is unsure", "development"),
    ("Change conveyor so that its board loads faster", "development"),
    ("Teach conveyor itself a new kind of review step", "development"),
    ("A two-minute video that explains our new recycling rules", "media"),
    ("Write an article about what we learned from the flood", "blog_article"),
    ("A year of weekly articles about gardening on a balcony", "blog_programme"),
    ("Rewrite our old Python price calculator in Rust with the same behaviour", "py2rust"),
]


def variants() -> dict[str, tuple[dict[str, str], list[str] | None]]:
    """Each variant: the option texts the model reads, and the bare codes among the facts."""
    wording = json.loads(WORDING.read_text())["project_type"]
    policy = next(
        policy
        for case in json.loads(POLICIES.read_text())["cases"]
        for policy in case["policies"]
        if policy["kind"] == "project.type"
    )
    today = {option["key"]: option["criteria"] for option in policy["options"]}
    clear = {choice["key"]: choice["criteria"] for choice in wording["choices"]}
    rest = json.loads(WORDING.read_text())["project_type_without_start"]
    codes = sorted([*clear, *(entry["key"] for entry in rest)])
    same = {key: clear[key] for key in today}
    return {
        "today": (today, codes),
        "clear text": (same, codes),
        "clear text, no codes": (same, None),
        "clear text, no codes, all startable types": (clear, None),
    }


def request(model: str, idea: str, options: dict[str, str], codes: list[str] | None) -> dict:
    facts: dict[str, object] = {"intent": idea}
    if codes is not None:
        facts["project_types"] = codes
    state = json.dumps(facts, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
    return {
        "model": model,
        "state": f"Decision question: {QUESTION}\n\nFacts:\n{state}",
        "questions": {
            "decision": {
                "type": "choice",
                "instructions": "Choose exactly one option key from `criteria` to answer the "
                "question in `state`.",
                "criteria": options,
            }
        },
    }


def self_test() -> None:
    assert len(IDEAS) >= 20, "at least 20 ideas"
    assert len({idea for idea, _ in IDEAS}) == len(IDEAS), "every idea once"
    found = variants()
    startable = found["clear text, no codes, all startable types"][0]
    for idea, expected in IDEAS:
        assert expected in startable, f"{expected} is no choice: {idea}"
    for name, (options, codes) in found.items():
        assert 2 <= len(options) <= 255 and all(options.values()), name
        sent = request("model", IDEAS[0][0], options, codes)
        assert sent["questions"]["decision"]["criteria"] == options, name
        assert ("project_types" in sent["state"]) == (codes is not None), name
    print(f"self-test ok: {len(IDEAS)} ideas, {len(found)} variants")


def ask(base_url: str, token: str, body: dict) -> tuple[str, float]:
    call = urllib.request.Request(
        base_url.rstrip("/") + "/v1/systemone",
        data=json.dumps(body).encode(),
        headers={"Content-Type": "application/json", "Authorization": f"Bearer {token}"},
    )
    with urllib.request.urlopen(call, timeout=30) as response:
        answer = json.load(response)["answers"]["decision"]
    if answer.get("error"):
        raise ValueError(answer["error"])
    return str(answer["choice"]), float(answer["confidence"])


def measure(base_url: str, token: str, model: str, threshold: float) -> int:
    failed = 0
    for name, (options, codes) in variants().items():
        ideas = [(idea, expected) for idea, expected in IDEAS if expected in options]
        right = sure = wrong_and_sure = 0
        confidences = []
        print(f"\n== {name} ({len(ideas)} ideas)")
        for idea, expected in ideas:
            try:
                choice, confidence = ask(base_url, token, request(model, idea, options, codes))
            except (urllib.error.URLError, TimeoutError, ValueError, KeyError, TypeError) as error:
                failed += 1
                print(f"  no answer  {idea}: {error}")
                continue
            confidences.append(confidence)
            right += choice == expected
            sure += confidence >= threshold
            wrong_and_sure += confidence >= threshold and choice != expected
            mark = "right" if choice == expected else f"wrong, expected {expected}"
            print(f"  {confidence:.2f} {choice:15} {mark}: {idea}")
        if confidences:
            print(
                f"  right {right}/{len(confidences)}, sure {sure}, sure but wrong "
                f"{wrong_and_sure}, mean confidence {sum(confidences) / len(confidences):.2f}"
            )
    print(f"\ncalls without an answer: {failed}")
    return 1 if failed else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--live", action="store_true", help="really ask the model")
    parser.add_argument("--base-url")
    parser.add_argument("--model", default="jev-latest")
    parser.add_argument("--threshold", type=float, default=0.7)
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    if not args.live:
        for name, (options, _) in variants().items():
            print(f"{name}: {len(options)} options, "
                  f"{sum(expected in options for _, expected in IDEAS)} ideas")
        print("nothing was asked; add --live and --base-url to measure")
        return 0
    token = os.environ.get("LAYA_TOKEN", "")
    if not args.base_url or not token:
        parser.error("--live needs --base-url and the LAYA_TOKEN environment variable")
    return measure(args.base_url, token, args.model, args.threshold)


if __name__ == "__main__":
    sys.exit(main())
