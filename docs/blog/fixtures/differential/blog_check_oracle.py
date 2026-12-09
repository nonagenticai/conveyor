#!/usr/bin/env python3
"""Differential oracle: scripts/blog_check.py:parse_manifest, copied verbatim from the
homepage repo at commit e181075b3bc3 (the B01 pin).

This is a test fixture, not a runtime checker. It prints the parsed manifest as JSON so the
Rust port can be proven byte-for-byte equal to the pinned Python on the same article bytes.
Delete it when B06 retires the Python parser.

    python3 -I blog_check_oracle.py <article.html>
"""
import json
import re
import sys

MANIFEST_RE = re.compile(r"(?s)\A<!--build\n(.*?)\n-->\n")


def parse_manifest(text):
    """Same contract as scripts/assemble.py: loose `key: value`, body after the block."""
    m = MANIFEST_RE.match(text)
    if not m:
        return None, text
    fields = {}
    for line in m.group(1).split("\n"):
        if not line.strip():
            continue
        key, _, val = line.partition(":")
        fields[key.strip()] = val.strip()
    return fields, text[m.end():]


def main() -> int:
    text = open(sys.argv[1], encoding="utf-8").read()
    fields, body = parse_manifest(text)
    print(json.dumps({"fields": fields, "body": body}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
