#!/usr/bin/env bash
# conveyor#3117 — WP-5: DB-truth remainder harness — archive the retired seed script (R-16),
# business_capability drop sequencing (R-15 / DU4 #3165) and the R-04 capability-catalogue
# adoption issue (DBT.2 and DBT.4).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/db_not_seed_refactor.sh DBT.2
#   bash scripts/ci/tests/db_not_seed_refactor.sh DBT.4
# Reads committed source, migrations, docs and evidence only: no network, no clock, no database,
# no cargo compile. Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=DBT.2 `scripts/build-programme-seed.py` is absent at HEAD and the archive record cites
#                 its retirement (R-16, deletion commit, re-pointed evidence); no script under
#                 `scripts/` runs on the retired script or retired build product; the
#                 `business_capability` drop is executed ONLY by DU4 #3165's canonical migration
#                 `0284_drop_business_capability.sql` (prepared locally, live-pending; any other
#                 migration dropping the table fails); `capability.code` stays tenant-unique
#                 (`capability_tenant_code_key`).
# @verify=dbt2shallow.1 the design-pack-publish workflow checks out fetch-depth: 2, so in a
#                 shallow clone DBT.2 skips only the dynamic git-history proof (the deletion
#                 commit is not in its truncated history); the archive record's citation of
#                 5a7d02ddd5, the HEAD-tree absence and the no-script-reference checks remain.
#                 In a full-clone run the ok line names the real depth-2 fixture that proves the
#                 same shallow path.
# @verify=dbt2shallow.2 in a full (non-shallow) clone DBT.2 executes the dynamic git-history
#                 proof: git log finds deletion commit 5a7d02ddd5, it is in the object store, git
#                 show records the deletion, and the archive record cites the commit; the ok line
#                 prints only when the proof actually ran and passed.
# @verify=dbt2shallow.3 a record without 5a7d02ddd5, a scripts/build-programme-seed.py at HEAD
#                 and a full repo whose history has no deletion commit all fail DBT.2's checks.
# @verify=DBT.4 the R-04 full capability catalogue adoption GitHub issue (opened as conveyor#3298 on
#                 2026-12-21) lists C-01…C-22 (22 defined, 21
#                 active, C-11 DEFERRED until M3 per R-11) with sources, adoption date 2026-12-19
#                 and the read-only duplicate check.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

check_dbt2() {
  if ! python3 -I - <<'PY'
import json
import re
import subprocess
import tempfile
from pathlib import Path

ROOT = Path.cwd()
SEED_SCRIPT = "scripts/build-programme-seed.py"
SEED_DELETION = "5a7d02ddd5"
ARCHIVE = "docs/evidence/architecture-preliminary/build-programme-seed-archive.md"
REMAINDER = "docs/evidence/architecture-preliminary/db-truth-remainder-prepared.md"
SAFE = "crates/store/src/safe_work_items.rs"
TEST = "crates/actions/tests/safe_work_items.rs"
PROGRAMME = "docs/design/data/programme.json"
MIGRATIONS = "migrations"

errors = []


def error(message):
    errors.append(f"DBT.2 {message}")


def read(path):
    p = ROOT / path
    if not p.is_file():
        error(f"missing file: {path}")
        return ""
    return p.read_text(encoding="utf-8", errors="ignore")


def norm(text):
    return re.sub(r"\s+", " ", text.replace("**", "").replace("`", ""))


def drop_table_business_capability(text):
    return re.search(
        r"(?is)\bDROP\s+TABLE\s+(?:IF\s+EXISTS\s+)?(?:[a-z_][a-z0-9_]*\.)?business_capability\b",
        text,
    ) is not None


def archive_errors(text):
    errs = []
    n = norm(text).lower()
    for needle in (
        "archived",
        "retired",
        "absent",
        "5a7d02ddd5",
        "r-16",
        "ap-16",
        "crates/store/src/seed_programme.rs",
        "scripts/build-coverage.py --check",
        "no script runs",
    ):
        if needle not in n:
            errs.append(f"archive record does not carry {needle!r}")
    return errs


def code_unique_errors(text):
    errs = []
    if not re.search(
        r"capability_tenant_code_key\s+UNIQUE\s*\(\s*tenant_id\s*,\s*code\s*\)", text
    ):
        errs.append("capability_tenant_code_key UNIQUE (tenant_id, code) is missing")
    if re.search(r"(?is)\bDROP\s+CONSTRAINT\s+(?:IF\s+EXISTS\s+)?capability_tenant_code_key\b", text):
        errs.append("capability_tenant_code_key is dropped")
    return errs


def migration_names():
    return sorted(
        q.name for q in (ROOT / "migrations").glob("*.sql")
        if re.match(r"^\d{4}_", q.name)
    )


def migration_numbers():
    out = []
    for name in migration_names():
        m = re.match(r"^(\d{4})_", name)
        if m:
            out.append((int(m.group(1)), name))
    return out


def migration_contract_errors(names, remainder_text):
    errs = []
    nums = []
    for name in names:
        m = re.match(r"^(\d{4})_", name)
        if m:
            nums.append((int(m.group(1)), name))
    if not nums:
        return ["no numbered migrations found"]
    max_num, max_name = max(nums)
    next_free = max_num + 1
    n = norm(remainder_text).lower()
    if f"{next_free:04d}" not in n:
        errs.append(f"remainder does not state the next free migration id {next_free:04d}")
    if max_name not in n:
        errs.append(f"remainder does not name the highest migration {max_name}")
    at_228 = [name for num, name in nums if num == 228]
    if at_228 != ["0228_tenant_memory_store.sql"]:
        errs.append(f"0228 migration is {at_228}, expected ['0228_tenant_memory_store.sql']")
    if "0228_tenant_memory_store.sql" not in n:
        errs.append("remainder does not name 0228_tenant_memory_store.sql")
    return errs


def git_runs(args, cwd=None):
    return subprocess.run(["git", *args], cwd=str(cwd or ROOT), capture_output=True, text=True)


def is_shallow_text(text):
    return text.strip() == "true"


def is_shallow_repo(cwd=None):
    # design-pack-publish checks out fetch-depth: 2 for its origin/main~1 bootstrap walk, so the
    # deletion commit is not in the clone's history or object store.
    res = git_runs(["rev-parse", "--is-shallow-repository"], cwd=cwd)
    return res.returncode == 0 and is_shallow_text(res.stdout)


def history_proof_applies(shallow):
    # The dynamic git-history proof runs in full clones only; a shallow clone still enforces the
    # archive citation, the HEAD-tree absence, the no-script-reference checks and the rest.
    return not shallow


def deletion_hashes(cwd=None):
    res = git_runs(["log", "--diff-filter=D", "--format=%H", "--", SEED_SCRIPT], cwd=cwd)
    hashes = [h for h in res.stdout.split() if h]
    if not hashes:
        # A non-shallow clone may keep the deletion record on another ref.
        res = git_runs(["log", "--all", "--diff-filter=D", "--format=%H", "--", SEED_SCRIPT], cwd=cwd)
        hashes = [h for h in res.stdout.split() if h]
    return hashes


def deletion_proof_errors(cwd, archive_text, expected_prefix):
    """The full-clone dynamic git-history proof for scripts/build-programme-seed.py."""
    errs = []
    deleted_hashes = deletion_hashes(cwd)
    if not deleted_hashes:
        errs.append("git log reports no deletion commit for scripts/build-programme-seed.py")
        return errs
    if not any(h.startswith(expected_prefix) for h in deleted_hashes):
        errs.append(f"git deletion hashes {deleted_hashes[:3]} do not include {expected_prefix}")
    known = next((h for h in deleted_hashes if h.startswith(expected_prefix)), deleted_hashes[0])
    if git_runs(["cat-file", "-e", f"{known}^{{commit}}"], cwd=cwd).returncode != 0:
        errs.append(f"deletion commit {known} is not in the object store")
    status = git_runs(["show", "--pretty=format:", "--name-status", known, "--", SEED_SCRIPT], cwd=cwd)
    if not re.search(r"(?m)^D\s+scripts/build-programme-seed\.py$", status.stdout):
        errs.append(f"git show {known[:10]} does not record scripts/build-programme-seed.py deleted")
    if known[:10] not in archive_text:
        errs.append(f"archive record does not cite the git deletion commit {known[:10]}")
    return errs


def git_history_fixture_gaps():
    """Throwaway repos prove the shallow signal, the full-clone proof and its refusal paths."""
    errs = []

    def git(repo, *args):
        return subprocess.run(
            [
                "git",
                "-c", "user.name=dbt2 fixture",
                "-c", "user.email=dbt2@example.invalid",
                "-c", "commit.gpgsign=false",
                *args,
            ],
            cwd=str(repo),
            capture_output=True,
            text=True,
        )

    def init_repo(repo):
        repo.mkdir()
        res = git(repo, "init", "-q")
        if res.returncode != 0:
            errs.append(f"git fixture: git init failed: {res.stderr.strip()}")
            return False
        return True

    def commit(repo, message, files):
        for name, text in files:
            target = repo / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8")
        res = git(repo, "add", *[name for name, _ in files])
        if res.returncode != 0:
            errs.append(f"git fixture: git add {message} failed: {res.stderr.strip()}")
            return False
        res = git(repo, "commit", "-q", "-m", message)
        if res.returncode != 0:
            errs.append(f"git fixture: git commit {message} failed: {res.stderr.strip()}")
            return False
        return True

    with tempfile.TemporaryDirectory(prefix="dbt2-history-") as tmp:
        base = Path(tmp)
        # A real full repo with a deletion commit and two later commits, and its depth-2 clone.
        src = base / "src"
        if init_repo(src):
            ok = commit(src, "add seed", [(SEED_SCRIPT, "# retired seed\n")])
            if ok and git(src, "rm", "-q", SEED_SCRIPT).returncode != 0:
                errs.append("git fixture: could not remove the seed script")
                ok = False
            ok = ok and commit(src, "remove seed", [("removed.txt", "removed\n")])
            for index in range(2):
                ok = ok and commit(src, f"note {index}", [(f"note-{index}.txt", "note\n")])
            if ok:
                shallow = base / "shallow"
                res = subprocess.run(
                    ["git", "clone", "-q", "--depth=2", "--no-local", src.as_uri(), str(shallow)],
                    capture_output=True,
                    text=True,
                )
                if res.returncode != 0:
                    errs.append(f"git fixture: depth-2 clone failed: {res.stderr.strip()}")
                else:
                    if not is_shallow_repo(shallow):
                        errs.append("git fixture: a depth-2 clone was not detected as shallow")
                    if is_shallow_repo(src):
                        errs.append("git fixture: the full source repo was detected as shallow")
                    if deletion_hashes(shallow):
                        errs.append("git fixture: the depth-2 clone unexpectedly carries the deletion commit")
                    full_dels = deletion_hashes(src)
                    if not full_dels:
                        errs.append("git fixture: the full repo lost its deletion commit")
                    else:
                        deletion_prefix = full_dels[0][:10]
                        citing = f"archive cites {deletion_prefix}"
                        if deletion_proof_errors(src, citing, deletion_prefix):
                            errs.append("git fixture: the full-clone proof rejected a real full repo")
                        if not any(
                            "archive record does not cite the git deletion commit" in problem
                            for problem in deletion_proof_errors(src, "archive without citation", deletion_prefix)
                        ):
                            errs.append("git fixture: the full-clone proof accepted an uncited deletion commit")
                        if not any(
                            "git log reports no deletion commit" in problem
                            for problem in deletion_proof_errors(shallow, citing, deletion_prefix)
                        ):
                            errs.append("git fixture: the full-clone proof did not fail in a shallow clone")
                    if history_proof_applies(is_shallow_repo(shallow)):
                        errs.append("git fixture: the history proof was required in a shallow clone")
                    if not history_proof_applies(is_shallow_repo(src)):
                        errs.append("git fixture: the history proof was skipped in a full clone")

        # A real full repo whose history has NO deletion commit: the full-clone proof must refuse.
        no_del = base / "no-deletion"
        if init_repo(no_del) and commit(no_del, "note only", [("note.txt", "note\n")]):
            if is_shallow_repo(no_del):
                errs.append("git fixture: the full no-deletion repo was detected as shallow")
            if not any(
                "git log reports no deletion commit" in problem
                for problem in deletion_proof_errors(no_del, "archive cites 5a7d02ddd5", SEED_DELETION)
            ):
                errs.append(
                    "git fixture: the full-clone proof accepted a full repo with no deletion commit"
                )
    return errs


def scan_script_refs(root):
    bad = []
    base = root / "scripts"
    if not base.is_dir():
        return bad
    skip = (root / "scripts/ci/tests/db_not_seed_refactor.sh").resolve()
    for p in sorted(base.rglob("*")):
        if not p.is_file() or p.resolve() == skip:
            continue
        try:
            text = p.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
        if "build-programme-seed" in text:
            bad.append(str(p.relative_to(root)))
    return bad


# 1. The retired seed script is absent at HEAD.
def head_seed_script_errors(root):
    if (root / SEED_SCRIPT).exists():
        return ["scripts/build-programme-seed.py exists at HEAD; it must stay retired (R-16)"]
    return []


for problem in head_seed_script_errors(ROOT):
    error(problem)

# 2. The archive record exists and carries the retirement evidence.
archive = read(ARCHIVE)
if archive:
    for problem in archive_errors(archive):
        error(problem)
    if "no live" not in archive.lower() and "documentary" not in archive.lower():
        error("archive record does not state that it makes no live DB claim")

# 2b. HEAD-tree check in both modes; in a full clone, the dynamic git-history proof.
res = git_runs(["cat-file", "-e", f"HEAD:{SEED_SCRIPT}"])
if res.returncode == 0:
    error("scripts/build-programme-seed.py is present in the HEAD tree; it must stay absent (R-16)")
shallow = is_shallow_repo()
full_proof_executed = False
history_errors = []
if history_proof_applies(shallow):
    full_proof_executed = True
    history_errors = deletion_proof_errors(ROOT, archive, SEED_DELETION)
    for problem in history_errors:
        error(problem)
# else: shallow clone (design-pack-publish checks out fetch-depth: 2). The deletion commit is
# not in the truncated history/object store, so only the archive record (which must cite
# 5a7d02ddd5 via archive_errors above), the HEAD-tree absence checked above and the checks below
# apply; the full-clone history proof is kept unchanged in the branch above.
if history_proof_applies(shallow) and not full_proof_executed:
    error("the full-clone dynamic git-history proof did not execute")

# 3. No script runs on the retired script or retired build product.
for bad in scan_script_refs(ROOT):
    error(f"scripts/** still references the retired seed script: {bad}")
publish_data = ROOT / "docs/design/scripts/publish-data.sh"
if publish_data.is_file():
    for lineno, line in enumerate(publish_data.read_text(encoding="utf-8", errors="ignore").splitlines(), 1):
        if "build-programme-seed" in line and not line.lstrip().startswith("#"):
            error(f"docs/design/scripts/publish-data.sh:{lineno} invokes the retired seed script")
for target in (
    "scripts/build-coverage.py",
    "scripts/check-output-standard.py",
    "crates/store/src/seed_programme.rs",
):
    if not (ROOT / target).is_file():
        error(f"re-pointed target missing: {target}")
coverage = read("scripts/build-coverage.py")
if "--check" not in coverage:
    error("scripts/build-coverage.py no longer offers --check")
# The retired build product is not committed.
tracked_coverage = ROOT / "docs/design/data/coverage.json"
if tracked_coverage.exists():
    # It may exist as a gitignored build product; it must not be tracked.
    import subprocess
    res = subprocess.run(
        ["git", "ls-files", "--error-unmatch", "docs/design/data/coverage.json"],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
    )
    if res.returncode == 0:
        error("docs/design/data/coverage.json is committed; it is a gitignored build product (R-16)")

# 4. The business_capability drop is NOT executed here.
migration_dir = ROOT / MIGRATIONS
migration_files = sorted(migration_dir.glob("*.sql")) if migration_dir.is_dir() else []
if not migration_files:
    error("no migrations found")
du4_drop = "0284_drop_business_capability.sql"


def drop_migration_errors(names_and_texts):
    errs = []
    for name, text in names_and_texts:
        if drop_table_business_capability(text) and name != du4_drop:
            errs.append(
                f"migration {name} drops business_capability; only DU4 #3165's canonical "
                f"migration {du4_drop} may drop it, not #3117"
            )
    if not any(name == du4_drop and drop_table_business_capability(text) for name, text in names_and_texts):
        errs.append(
            f"DU4 #3165 canonical drop migration {du4_drop} is missing or does not drop business_capability"
        )
    return errs


for problem in drop_migration_errors(
    [(path.name, path.read_text(encoding="utf-8", errors="ignore")) for path in migration_files]
):
    error(problem)

m0145 = read("migrations/0145_safe_work_items.sql")
m0187 = read("migrations/0187_capability_merge.sql")
if "CREATE TABLE business_capability" not in m0145:
    error("migrations/0145_safe_work_items.sql no longer creates business_capability")
if "FROM business_capability" not in m0187:
    error("migrations/0187_capability_merge.sql no longer copies business_capability rows")
if "retained unchanged for one release" not in norm(m0187):
    error("migrations/0187_capability_merge.sql lost the one-release retention note")
safe = read(SAFE)
if "business_capability" not in safe or "reads and writes only `capability`" not in safe:
    error("crates/store/src/safe_work_items.rs lost the retained-rollback / reads-only-capability note")
if "rollback path" not in safe:
    error("crates/store/src/safe_work_items.rs lost the rollback-path note")
test = read(TEST)
if "capability_table_comment_disambiguates" not in test or "business_capability" not in test:
    error("crates/actions/tests/safe_work_items.rs no longer asserts the business_capability drop")

# 5. The remainder record states the sequencing gate and the code-unique constraint.
remainder = read(REMAINDER)
if remainder:
    n = norm(remainder).lower()
    for needle in (
        "#3165",
        "du4",
        "business_capability",
        "not dropped here",
        "canonical drop contract",
        "one full release",
        "#3150",
        "#3147",
        "#3159",
        "renumbered",
        "r-15",
    ):
        if needle not in n:
            error(f"db-truth remainder record does not carry {needle!r}")
    for problem in migration_contract_errors(migration_names(), remainder):
        error(problem)
    # Negative fixture: a tampered next-free id in the record must fail.
    bad = re.sub(r"\b\d{4}\b", "9999", remainder)
    if not migration_contract_errors(migration_names(), bad):
        error("negative fixture: migration_contract_errors accepted a record without the next free migration id")

# 6. capability.code stays tenant-unique.
m0020 = read("migrations/0020_capability.sql")
for problem in code_unique_errors(m0020):
    error(f"migrations/0020_capability.sql: {problem}")
for path in migration_files:
    text = path.read_text(encoding="utf-8", errors="ignore")
    if re.search(r"(?is)\bDROP\s+CONSTRAINT\s+(?:IF\s+EXISTS\s+)?capability_tenant_code_key\b", text):
        error(f"migration {path.name} drops capability_tenant_code_key")
m0237 = ROOT / "migrations/0288_capability_domain_vocabulary.sql"
if not m0237.is_file():
    error("migrations/0288_capability_domain_vocabulary.sql missing (C-U1)")
else:
    text0237 = m0237.read_text(encoding="utf-8", errors="ignore")
    if "DROP TABLE capability" in text0237:
        error("0288 drops the capability table")
    if "capability_tenant_code_key" in text0237:
        error("0288 changes the tenant-unique capability.code constraint")

# 7. DU4 is the committed canonical drop contract in the issue registry.
programme_path = ROOT / PROGRAMME
issues = []
if programme_path.is_file():
    try:
        programme_doc = json.loads(programme_path.read_text(encoding="utf-8"))
        embedded = programme_doc.get("issue_registry") if isinstance(programme_doc, dict) else {}
        issues = embedded.get("issues") or [] if isinstance(embedded, dict) else []
    except (json.JSONDecodeError, KeyError, TypeError) as exc:
        error(f"{PROGRAMME} snapshot issue_registry unreadable: {exc}")
if issues:
    by_number = {it.get("number"): it for it in issues if isinstance(it, dict)}
    du4 = by_number.get(3165)
    if not du4:
        error("issue #3165 (DU4 canonical business_capability drop) is absent from the snapshot issue_registry")
    else:
        title = str(du4.get("title") or "")
        if "DU4" not in title or "business_capability" not in title:
            error(f"issue #3165 is not the DU4 business_capability drop contract: {title!r}")
        labels = {l.get("name") for l in (du4.get("labels") or []) if isinstance(l, dict)}
        # #3165 was unblocked to status:ready on 2026-12-25 and closed completed on 2026-12-28
        # by merged #4354 once its canonical migration 0284_drop_business_capability.sql landed.
        # While the issue is open it must carry a queue label; once closed the drop migration
        # must be present in the tree.
        state = du4.get("state")
        if state == "OPEN":
            if not ({"status:blocked", "status:ready"} & labels):
                error(f"issue #3165 is open without a queue status: labels={sorted(labels)}")
        elif state == "CLOSED":
            if not (ROOT / "migrations/0284_drop_business_capability.sql").is_file():
                error("issue #3165 is closed but migrations/0284_drop_business_capability.sql is absent")
        else:
            error(f"issue #3165 has an unexpected state: state={state!r} labels={sorted(labels)}")
    parent = by_number.get(3117)
    if not parent or "R-04" not in str(parent.get("title") or "") or "business_capability" not in str(parent.get("title") or ""):
        error("issue #3117 is absent or no longer the R-04 / business_capability remainder")

# 8. Negative fixtures: tampered content must be refused by the same checks.
if not archive_errors("retired only"):
    error("negative fixture: archive_errors accepted a record without the retirement evidence")
_citation_problems = None
if archive:
    _archive_no_citation = re.sub(re.escape(SEED_DELETION), "0000000000", archive)
    _citation_problems = archive_errors(_archive_no_citation)
if _citation_problems is None:
    error("negative fixture: the archive-citation fixture did not execute")
elif not any(f"archive record does not carry {SEED_DELETION!r}" in problem for problem in _citation_problems):
    error("negative fixture: archive_errors accepted a record without 5a7d02ddd5")
elif any(
    problem.startswith("archive record does not carry") and SEED_DELETION not in problem
    for problem in _citation_problems
):
    error("negative fixture: removing only 5a7d02ddd5 tripped an unrelated archive check")
if not is_shallow_text("true\n") or is_shallow_text("false\n"):
    error("negative fixture: git rev-parse --is-shallow-repository output parsing is wrong")
if history_proof_applies(True):
    error("negative fixture: a shallow clone must skip the dynamic git-history proof")
if not history_proof_applies(False):
    error("negative fixture: a full clone must keep the dynamic git-history proof")
history_fixture_problems = None
history_fixture_problems = git_history_fixture_gaps()
history_fixture_ran = history_fixture_problems is not None
if history_fixture_problems:
    for problem in history_fixture_problems:
        error(problem)
if not history_fixture_ran:
    error("negative fixture: the git-history fixture did not execute")
head_fixture_problems = None
with tempfile.TemporaryDirectory(prefix="dbt2-head-") as _head_tmp:
    _head_root = Path(_head_tmp)
    (_head_root / "scripts").mkdir()
    (_head_root / SEED_SCRIPT).write_text("# retired seed\n", encoding="utf-8")
    head_fixture_problems = head_seed_script_errors(_head_root)
if head_fixture_problems is None:
    error("negative fixture: the HEAD-tree fixture did not execute")
elif not head_fixture_problems:
    error("negative fixture: a seed script present at HEAD was accepted")
if not drop_table_business_capability("DROP TABLE business_capability;"):
    error("negative fixture: the drop detector missed DROP TABLE business_capability")
if not code_unique_errors(m0020.replace("UNIQUE (tenant_id, code)", "")):
    error("negative fixture: code_unique_errors accepted a schema without the tenant-unique constraint")
_actual_drop = (migration_dir / du4_drop).read_text(encoding="utf-8", errors="ignore")
if not drop_migration_errors([("0284_drop_business_capability.sql", _actual_drop), ("0999_rogue.sql", "DROP TABLE business_capability;")]):
    error("negative fixture: drop_migration_errors accepted a non-DU4 drop migration")
if not drop_migration_errors([("0284_drop_business_capability.sql", "-- empty")]):
    error("negative fixture: drop_migration_errors accepted a missing DU4 drop")

if errors:
    for e in errors:
        print("FAIL:", e)
    raise SystemExit(1)
print(
    "ok: DBT.2 seed script archived (absent at HEAD; no script runs on retired artifacts); "
    "business_capability dropped only by DU4 #3165 canonical migration 0284 (prepared live-pending); "
    "capability.code tenant-unique"
)
if shallow:
    print(
        "ok: dbt2shallow.1 shallow checkout (--is-shallow-repository=true): dynamic git-history "
        "proof skipped; archive citation of 5a7d02ddd5, HEAD tree absent and no script references enforced"
    )
elif full_proof_executed and not history_errors and history_fixture_ran:
    print(
        "ok: dbt2shallow.1 depth-2 fixture (real throwaway clone): shallow path skips only the "
        "dynamic git-history proof; archive citation and HEAD absence enforced"
    )
if full_proof_executed and not history_errors:
    print(
        "ok: dbt2shallow.2 full clone: dynamic git-history proof executed — deletion commit "
        f"{SEED_DELETION} in history and object store, git show records the deletion, archive cites it"
    )
if shallow:
    print(
        "ok: dbt2shallow.3 shallow checkout negative guards: archive without 5a7d02ddd5 and a "
        "seed script at HEAD are refused"
    )
elif history_fixture_ran and _citation_problems and head_fixture_problems is not None:
    print(
        "ok: dbt2shallow.3 negative fixtures: archive without 5a7d02ddd5, seed script at HEAD and "
        "a full repo with no deletion commit are refused"
    )
PY
  then
    fail=1
  fi
}

check_dbt4() {
  if ! python3 -I - <<'PY'
import json
import re
from pathlib import Path

ROOT = Path.cwd()
BODY = "docs/evidence/architecture-preliminary/prepared-issues/r04-capability-catalogue-adoption.md"
REMAINDER = "docs/evidence/architecture-preliminary/db-truth-remainder-prepared.md"
SOURCE_DECISION = "docs/conveyor-strategy-architecture-2026-12-19/00-decisions/02-capability-catalogue-decision.md"
REGISTER = "docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md"
TRACE = "docs/conveyor-strategy-architecture-2026-12-19/TRACEABILITY.md"
FRAMEWORK = "docs/conveyor-strategy-architecture-2026-12-19/03-sources/06-framework-application.md"
EXPECTED = [f"C-{i:02d}" for i in range(1, 23)]
SOURCE_NAMES = {}
SOURCE_DOMAINS = {}

errors = []


def error(message):
    errors.append(f"DBT.4 {message}")


def read(path):
    p = ROOT / path
    if not p.is_file():
        error(f"missing file: {path}")
        return ""
    return p.read_text(encoding="utf-8", errors="ignore")


def norm(text):
    return re.sub(r"\s+", " ", text.replace("**", "").replace("`", ""))


def r04_errors(text):
    errs = []
    source_names = SOURCE_NAMES
    source_domains = SOURCE_DOMAINS
    n = norm(text).lower()
    if "opened on github" not in n:
        errs.append("prepared issue body does not state that it is opened on GitHub")
    if "opened_issue: 3298" not in text:
        errs.append("prepared issue body does not record its opened GitHub issue #3298")
    if "2026-12-21" not in text:
        errs.append("prepared issue body does not date the opening 2026-12-21")
    if "prepared" not in n:
        errs.append("prepared issue body is not marked prepared")
    present = {f"C-{m}" for m in re.findall(r"\bC-(\d{2})\b", text)}
    missing = [cid for cid in EXPECTED if cid not in present]
    if missing:
        errs.append(f"capability catalogue rows missing: {missing}")
    rows = re.findall(r"^\|\s*(C-\d{2})\s*\|([^\n|]*)\|([^\n|]*)\|([^\n|]*)\|", text, re.M)
    status = {cid: st.strip() for cid, _name, _dom, st in rows}
    names = {cid: name.strip() for cid, name, _dom, _st in rows}
    domains = {cid: dom.strip() for cid, _name, dom, _st in rows}
    if len(status) != 22:
        errs.append(f"catalogue table carries {len(status)} C rows, expected 22")
    for cid in EXPECTED:
        if source_names and cid in source_names and names.get(cid) != source_names[cid]:
            errs.append(f"{cid} name {names.get(cid)!r} does not match the catalogue source {source_names[cid]!r}")
        if source_domains and cid in source_domains and domains.get(cid) != source_domains[cid]:
            errs.append(f"{cid} domain {domains.get(cid)!r} does not match the catalogue source {source_domains[cid]!r}")
    c11 = status.get("C-11", "")
    if "DEFERRED" not in c11.upper() or "M3" not in text or "R-11" not in text:
        errs.append("C-11 is not marked DEFERRED until M3 per R-11")
    active = [cid for cid in EXPECTED if cid != "C-11" and "active" in status.get(cid, "").lower()]
    if len(active) != 21:
        errs.append(f"active rows in the catalogue table = {len(active)}, expected 21")
    for phrase in ("22 defined", "21 active", "C-01…C-10", "C-12…C-22"):
        if phrase not in norm(text):
            errs.append(f"prepared issue body does not state {phrase!r}")
    if "2026-12-19" not in text:
        errs.append("prepared issue body lacks the adoption date 2026-12-19")
    for token in (
        "R-04",
        "R-11",
        "DECISION-REGISTER.md",
        "02-capability-catalogue-decision.md",
        "TRACEABILITY.md",
        "06-framework-application.md",
    ):
        if token not in text:
            errs.append(f"prepared issue body does not cite {token}")
    if "duplicate check" not in n or "no existing open issue" not in n:
        errs.append("prepared issue body lacks the read-only duplicate check record")
    return errs


body = read(BODY)
# Parse the committed catalogue source for names (section 3a) and domains (TRACEABILITY (b)).
decision = read(SOURCE_DECISION)
register = read(REGISTER)
trace = read(TRACE)
read(FRAMEWORK)
for cid, name in re.findall(r"^\|\s*\*\*(C-\d{2})\*\*\s*\|\s*\*\*(.+?)\*\*", decision, re.M):
    SOURCE_NAMES[cid] = name.strip()
if trace:
    sec = trace.split("## (b) C-01", 1)[1].split("## ", 1)[0] if "## (b) C-01" in trace else ""
    for cid, dom in re.findall(r"^\|\s*(C-\d{2})\s*\|\s*([a-z_]+)", sec, re.M):
        SOURCE_DOMAINS[cid] = dom.strip()
if len(SOURCE_NAMES) != 22:
    error(f"parsed {len(SOURCE_NAMES)} capability names from the source decision, expected 22")
if len(SOURCE_DOMAINS) != 22:
    error(f"parsed {len(SOURCE_DOMAINS)} capability domains from TRACEABILITY (b), expected 22")
if body:
    for problem in r04_errors(body):
        error(problem)
if decision:
    for cid in EXPECTED:
        if cid not in decision:
            error(f"{SOURCE_DECISION} does not define {cid}")
if register:
    if "R-04" not in register or "R-11" not in register:
        error("DECISION-REGISTER.md does not carry R-04 / R-11")
    if "C-01…C-22" not in register:
        error("DECISION-REGISTER.md does not carry the C-01…C-22 catalogue")
if trace:
    for cid in EXPECTED:
        if cid not in trace:
            error(f"TRACEABILITY.md does not carry {cid}")

# The remainder record points at the prepared adoption issue.
remainder = read(REMAINDER)
if remainder and "r04-capability-catalogue-adoption.md" not in remainder:
    error("db-truth remainder record does not reference the prepared R-04 issue body")
if "3298" not in remainder or "opened" not in remainder.lower():
    error("db-truth remainder record does not name the opened R-04 issue #3298")

# Negative fixtures: tampering the prepared body must fail the same check.
tampered = re.sub(r"^\|\s*C-11\s*\|[^\n]*$", "", body, flags=re.M)
if not r04_errors(tampered):
    error("negative fixture: r04_errors accepted a body without C-11")
tampered2 = body.replace("opened on GitHub", "")
if not r04_errors(tampered2):
    error("negative fixture: r04_errors accepted a body without the opened marker")
if SOURCE_NAMES:
    first_name = SOURCE_NAMES.get("C-01", "")
    tampered_name = body.replace(first_name, first_name.replace("Portfolio", "Programme"), 1)
    if tampered_name != body and not r04_errors(tampered_name):
        error("negative fixture: r04_errors accepted a tampered capability name")
    row = next((ln for ln in body.splitlines() if ln.startswith("| C-01 |")), "")
    if row:
        cells = row.split("|")
        bad_row = "|".join(cells[:3] + [cells[3].replace(cells[3].strip(), "platform_tools_tampered")] + cells[4:])
        tampered_dom = body.replace(row, bad_row, 1)
        if not r04_errors(tampered_dom):
            error("negative fixture: r04_errors accepted a tampered capability domain")

if errors:
    for e in errors:
        print("FAIL:", e)
    raise SystemExit(1)
print(
    "ok: DBT.4 R-04 full capability catalogue adoption issue opened on 2026-12-21 as conveyor#3298 "
    "with C-01…C-22, 22 defined / 21 active / C-11 DEFERRED until M3 per R-11 and sources"
)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  DBT.2) check_dbt2 ;;
  DBT.4) check_dbt4 ;;
  *)
    echo "usage: bash scripts/ci/tests/db_not_seed_refactor.sh {DBT.2|DBT.4}" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "FAIL: $scenario" >&2
  exit 1
fi
exit 0
