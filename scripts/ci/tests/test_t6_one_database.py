#!/usr/bin/env python3
"""T6's delivery record lives in one database, reached by one service (CON-07).

    python3 -I scripts/ci/tests/test_t6_one_database.py

T6 owns the development-project record: `development_project`, `development_step`,
`development_closure` and `dev_gate_set`. One service = one database = one database user means the
conveyor service alone creates, reads and writes them. Each rule is checked on the tree and then on
a copy with one planted violation, so a rule that stopped looking would fail here.

This only reads source and manifests; it runs no database. The behaviour, another service's role
refused by a real Postgres, is crates/store/tests/development_record_ownership.rs. Which role each
deployed service logs in as is in the sealed Secrets and is checked by neither.
"""

from __future__ import annotations

import re
import shutil
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
T6_TABLES = ("development_project", "development_step", "development_closure", "dev_gate_set")
# The crates that hold conveyor's own schema access.
RECORD_CRATES = {"conveyor-store", "conveyor-actions", "conveyor-api"}
# The one service that may link them.
SERVICE = "apps/server"


def manifests(root: Path) -> dict[str, tuple[Path, dict]]:
    found = {}
    for path in sorted([*root.glob("apps/*/Cargo.toml"), *root.glob("crates/*/Cargo.toml")]):
        data = tomllib.loads(path.read_text(encoding="utf-8"))
        found[data["package"]["name"]] = (path.parent, data)
    return found


def depends(data: dict) -> set[str]:
    """The packages one manifest names itself (dev-dependencies excluded)."""
    named = set()
    for table in [data, *data.get("target", {}).values()]:
        for section in ("dependencies", "build-dependencies"):
            for key, spec in table.get(section, {}).items():
                named.add(spec.get("package", key) if isinstance(spec, dict) else key)
    return named


# A path into conveyor's schema from another service's source. `conveyor-auth` is shared for its
# token checks and builds with conveyor-store, so linking it is not access; its `authn` and
# `licence` modules take a pool on conveyor's tables, so calling them is.
ACCESS = re.compile(r"\b(conveyor_(?:store|actions|api)|conveyor_auth::(?:authn|licence))\b")


def foreign_access(root: Path) -> list[str]:
    """Services other than conveyor that depend on, or call into, conveyor's record crates."""
    found = []
    for path, data in manifests(root).values():
        home = path.relative_to(root)
        if path.parent.name != "apps" or str(home) == SERVICE:
            continue
        if hit := depends(data) & RECORD_CRATES:
            found.append(f"{home} depends on {', '.join(sorted(hit))}")
        for source in sorted((path / "src").glob("**/*.rs")):
            code = "\n".join(
                line for line in source.read_text(encoding="utf-8").splitlines()
                if not line.lstrip().startswith("//")
            )
            if call := ACCESS.search(code):
                found.append(f"{source.relative_to(root)} calls {call.group(1)}")
    return found


def foreign_tables(root: Path) -> list[str]:
    """Another service's migrations or source that names a T6 table."""
    pattern = re.compile(r"\b(" + "|".join(T6_TABLES) + r")\b")
    found = []
    for path in sorted(root.glob("apps/*/**/*")):
        if path.suffix not in {".sql", ".rs"} or path.is_relative_to(root / SERVICE):
            continue
        if {"tests", "contract"} & set(path.relative_to(root).parts):
            continue
        if hit := pattern.search(path.read_text(encoding="utf-8")):
            found.append(f"{path.relative_to(root)} names {hit.group(1)}")
    return found


def creators(root: Path) -> dict[str, list[str]]:
    """Which migration set creates each T6 table."""
    made: dict[str, list[str]] = {table: [] for table in T6_TABLES}
    for path in sorted([*root.glob("migrations/*.sql"), *root.glob("apps/*/*migrations/*.sql")]):
        text = path.read_text(encoding="utf-8")
        for table in T6_TABLES:
            if re.search(rf"CREATE TABLE (IF NOT EXISTS )?(public\.)?{table}\b", text):
                made[table].append(str(path.parent.relative_to(root)))
    return made


def databases(root: Path) -> set[str]:
    """The database names conveyor's three connection defaults point at."""
    text = (root / "crates/api/src/config.rs").read_text(encoding="utf-8")
    urls = re.findall(r'"postgres://([^:"]+):[^@"]*@[^/"]+/([^"?]+)"', text.split("#[cfg(test)]")[0])
    return {database for _, database in urls}


class OneDatabase(unittest.TestCase):
    def planted(self, *files: str) -> Path:
        """A small copy of the tree to plant one violation in."""
        root = Path(tempfile.mkdtemp(prefix="t6-one-database."))
        self.addCleanup(shutil.rmtree, root)
        for name in ["crates/api/src/config.rs", *files]:
            (root / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(ROOT / name, root / name)
        for path in [*ROOT.glob("apps/*/Cargo.toml"), *ROOT.glob("crates/*/Cargo.toml")]:
            target = root / path.relative_to(ROOT)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(path, target)
        return root

    # @verify=T6-WP1.1
    def test_only_the_conveyor_service_reaches_the_crates_that_hold_the_record(self) -> None:
        server = manifests(ROOT)["conveyor-server"][1]
        self.assertTrue(
            RECORD_CRATES <= depends(server),
            "the conveyor service must itself use the record crates, or this rule checks nothing",
        )
        self.assertEqual(foreign_access(ROOT), [])

        root = self.planted()
        manifest = root / "apps/licenses/Cargo.toml"
        manifest.write_text(
            manifest.read_text(encoding="utf-8").replace(
                "[dependencies]\n",
                '[dependencies]\nconveyor-store = { path = "../../crates/store" }\n', 1),
            encoding="utf-8",
        )
        call = root / "apps/scientific/src/peek.rs"
        call.parent.mkdir(parents=True, exist_ok=True)
        call.write_text("use conveyor_auth::authn::authenticate;\n", encoding="utf-8")
        self.assertEqual(
            foreign_access(root),
            ["apps/licenses depends on conveyor-store",
             "apps/scientific/src/peek.rs calls conveyor_auth::authn"],
        )

    # @verify=T6-WP1.2
    def test_no_other_service_creates_or_names_a_t6_table(self) -> None:
        self.assertEqual(creators(ROOT), {table: ["migrations"] for table in T6_TABLES})
        self.assertEqual(foreign_tables(ROOT), [])

        root = self.planted()
        query = root / "apps/research/src/peek.rs"
        query.parent.mkdir(parents=True, exist_ok=True)
        query.write_text('const Q: &str = "SELECT id FROM development_step";\n', encoding="utf-8")
        copy = root / "apps/licenses/migrations/0099_copy.sql"
        copy.parent.mkdir(parents=True, exist_ok=True)
        copy.write_text("CREATE TABLE dev_gate_set (id uuid);\n", encoding="utf-8")
        self.assertEqual(
            foreign_tables(root),
            ["apps/licenses/migrations/0099_copy.sql names dev_gate_set",
             "apps/research/src/peek.rs names development_step"],
        )
        self.assertEqual(creators(root)["dev_gate_set"], ["apps/licenses/migrations"])

    # @verify=T6-WP1.3
    def test_the_service_has_one_database_behind_its_three_connections(self) -> None:
        self.assertEqual(len(databases(ROOT)), 1, databases(ROOT))

        root = self.planted()
        config = root / "crates/api/src/config.rs"
        config.write_text(
            config.read_text(encoding="utf-8").replace("5439/conveyor_dev", "5439/licenses_dev", 1),
            encoding="utf-8",
        )
        self.assertEqual(databases(root), {"conveyor_dev", "licenses_dev"})


if __name__ == "__main__":
    unittest.main(verbosity=2)
