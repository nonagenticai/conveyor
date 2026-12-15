#!/usr/bin/env python3
"""A minimal repository script the route fixtures execute (conveyor#2512).

It proves the `script` route is a real execution: the attestation runs this file, reads its exit
code, and never inspects it as a test corpus. Its output names the arguments it received so a
fixture can confirm the command was the one declared.

    python3 -I scripts/ci/tests/route_probe.py --fixture
"""

import json
import sys


def main() -> int:
    print(json.dumps({"route": "script", "argv": sys.argv[1:]}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
