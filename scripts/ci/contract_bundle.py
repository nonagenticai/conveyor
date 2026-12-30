#!/usr/bin/env python3
"""One JSON file with the issue and PR facts the contract checks need (#4588).

`pr_contract.py --bundle FILE` and `board.py --dor N --bundle FILE` read it and call no `gh`.
Objects are GitHub's own, unchanged, so MCP tool output can be pasted in:

  {"schema": "contract-bundle/v1", "repo": "owner/name",
   "issue": <issue>,                      github_issues_get
   "open_units": [<issue>, ...],          github_issues_list (open, label `unit`), every page
   "open_units_complete": true,           set only after the last page was read
   "issues": {"<n>": <issue>},            each blocker, each further issue the PR closes, and
                                          each issue an open PR closes
   "pull_request": <pull request>,        github_pulls_get
   "changed_files": ["path", ...],        as many as `pull_request.changed_files` counts
   "commits": ["<sha>", ...],             as many as `pull_request.commits` counts
   "runs": {"<run id>": "<conclusion>"},  each run the PR body cites
   "open_pull_requests": [<pull request>, ...]}

A fact that a check needs and the file does not carry is refused by name (`MissingFact`). It is
never looked up, defaulted or assumed. The file is only as true as its author: these checks
preview the verdict, and the required `pr-contract` job reads the live facts itself.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

SCHEMA = "contract-bundle/v1"


class MissingFact(Exception):
    """The bundle cannot answer a question a check asked."""


def label_names(value: Any) -> list[str]:
    names = [row.get("name") if isinstance(row, dict) else row for row in value]
    return [name for name in names if isinstance(name, str)]


class Bundle:
    def __init__(self, data: Any, repo: str | None = None):
        if not isinstance(data, dict) or data.get("schema") != SCHEMA:
            raise MissingFact(f"the bundle is not a `{SCHEMA}` object")
        if repo and data.get("repo") != repo:
            raise MissingFact(f"the bundle is for repo {data.get('repo')!r}, not {repo}")
        self.data = data

    @classmethod
    def load(cls, path: str, repo: str | None = None) -> "Bundle":
        try:
            return cls(json.loads(Path(path).read_text(encoding="utf-8")), repo)
        except (OSError, UnicodeDecodeError, json.JSONDecodeError) as error:
            raise MissingFact(f"the bundle is unreadable: {error}") from error

    def need(self, *keys: Any, kind: type | tuple = str) -> Any:
        """The value at a key path, or a refusal that names the path."""
        value: Any = self.data
        for key in keys:
            value = value.get(key) if isinstance(value, dict) else None
        # bool is an int subclass: `number: true` is not a number
        if not isinstance(value, kind) or (isinstance(value, bool) and kind is not bool):
            raise MissingFact(f"`{'.'.join(map(str, keys))}` is absent from the bundle or malformed")
        return value

    def strings(self, key: str) -> list[str]:
        rows = self.need(key, kind=list)
        if not all(isinstance(row, str) and row for row in rows):
            raise MissingFact(f"`{key}` must be a list of strings")
        return rows

    def counted(self, key: str) -> list[str]:
        """A list from the PR that must be as long as the PR object says; a cut page is refused."""
        rows, total = self.strings(key), self.need("pull_request", key, kind=int)
        found = len(set(rows))
        if found != total:
            raise MissingFact(f"`{key}` carries {found} of the {total} that `pull_request.{key}` counts")
        return rows

    def objects(self, key: str) -> list[dict]:
        rows = self.need(key, kind=list)
        if not all(isinstance(row, dict) for row in rows):
            raise MissingFact(f"`{key}` must be a list of objects")
        return rows

    def issue_path(self, number: int) -> tuple[str, ...]:
        """Where issue `number` lives: the unit itself under `issue`, any other under `issues`."""
        unit = self.data.get("issue")
        if isinstance(unit, dict) and unit.get("number") == number:
            return ("issue",)
        return ("issues", str(number))

    def issue_state(self, number: int) -> str:
        return self.need(*self.issue_path(number), "state").lower()

    def issue_labels(self, number: int) -> list[str]:
        return label_names(self.need(*self.issue_path(number), "labels", kind=list))

    def issue(self, number: int | None = None) -> dict:
        """The unit issue, or issue `number`, in the shape `board.py` reads."""
        path = ("issue",) if number is None else self.issue_path(number)
        unit = self.need("issue", "number", kind=int)
        if path[0] == "issues" and str(number) not in (self.data.get("issues") or {}):
            raise MissingFact(f"the bundle carries issue #{unit}, not #{number}")
        row = self.need(*path, kind=dict)
        if number is not None and row.get("number") != number:
            raise MissingFact(f"`{'.'.join(path)}` is issue #{row.get('number')}, not #{number}")
        return self.board_row(row, ".".join(path))

    def board_row(self, row: dict, where: str) -> dict:
        created = row.get("created_at") or row.get("createdAt")
        if not isinstance(row.get("number"), int) or not isinstance(created, str):
            raise MissingFact(f"`{where}` needs `number` and `created_at`")
        if not isinstance(row.get("labels"), list) or "body" not in row:
            raise MissingFact(f"`{where}` #{row['number']} needs `labels` and `body`")
        return {
            "number": row["number"],
            "title": row.get("title") or "",
            "labels": [{"name": name} for name in label_names(row["labels"])],
            "createdAt": created,
            "body": row["body"] or "",
        }

    def open_units(self) -> list[dict]:
        rows = [self.board_row(row, "open_units") for row in self.objects("open_units")]
        if not self.need("open_units_complete", kind=bool):
            raise MissingFact("`open_units_complete` is false: read every page of the open units")
        # The queue contains the unit itself; a list without it is some other or a partial list.
        if self.need("issue", "number", kind=int) not in {row["number"] for row in rows}:
            raise MissingFact("`open_units` does not list the issue itself, so it is not the whole queue")
        return rows

    @staticmethod
    def pr_row(row: dict, where: str) -> dict:
        """A pull request in the shape `pr_contract.py` reads (`--pr-file`, `--prs`)."""
        head = row.get("head")
        ref = head.get("ref") if isinstance(head, dict) else None
        if not ref or not isinstance(row.get("number"), int) or not isinstance(row.get("labels"), list):
            raise MissingFact(f"`{where}` needs `number`, `head.ref` and `labels`")
        if "body" not in row or not row.get("created_at") or not row.get("state"):
            raise MissingFact(f"`{where}` #{row['number']} needs `body`, `created_at` and `state`")
        return {
            "number": row["number"],
            "head_ref": ref,
            "created_at": row["created_at"],
            "labels": label_names(row["labels"]),
            "body": row["body"] or "",
            "state": row["state"],
            "merged_at": row.get("merged_at"),
        }
