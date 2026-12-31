#!/usr/bin/env bash
# @verify=ASKTYPE.10 the proposed type descriptions and the sample ideas check themselves, offline
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
python3 -I scripts/measure-type-options.py --self-test
echo "ok: ASKTYPE.10"
