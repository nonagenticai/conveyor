#!/usr/bin/env bash
# T15 WP1 (#4081, wp:88e3dd3b) — CON-07 for tool authoring: one service, one database, one user.
# @verify=t15-wp1.1 the tool-authoring tables are created and read by conveyor alone
# @verify=t15-wp1.2 the tool-authoring route opens no database connection of its own
# @verify=t15-wp1.3 no tool-authoring row can hold a credential value, only a secret's name
# Offline and source text only: it runs no behaviour. The behaviour is t15-wp1.4 and t15-wp1.5,
# the Rust tests the T15 brief names.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
case "${1:-all}" in
  all | t15-wp1.1 | t15-wp1.2 | t15-wp1.3) ;;
  *) echo "usage: bash scripts/ci/tests/t15_one_database.sh [t15-wp1.1|t15-wp1.2|t15-wp1.3]" >&2; exit 2 ;;
esac
exec python3 -I scripts/ci/tests/test_t15_one_database.py "${1:-all}"
