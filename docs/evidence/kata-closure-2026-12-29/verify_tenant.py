"""Read-only tenant-wide read-back of the kata D13 closure chain.

Run after the live closure (operator path from CONVEYOR_SSH_KEY/CONVEYOR_HOST); prints
project status counts, tranche states, reviews, pending approvals, decision kinds, board,
programme baselines, delegation doc and document counts. Never writes to the database.
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import kata  # noqa: E402


def main():
    tid = kata.TENANT_ID
    print("projects:", kata.psql(f"SELECT string_agg(status || '=' || n, ', ') FROM (SELECT status, count(*) n FROM project WHERE tenant_id='{tid}' GROUP BY status) s;"))
    print("tranches:", kata.psql(f"SELECT string_agg(state || '=' || n, ', ') FROM (SELECT state, count(*) n FROM programme_tranche WHERE tenant_id='{tid}' GROUP BY state) s;"))
    print("tranche_numbers:", kata.psql(f"SELECT string_agg(number || ':' || state, ',' ORDER BY number) FROM programme_tranche WHERE tenant_id='{tid}';"))
    print("reviews:", kata.psql(f"SELECT count(*) FROM programme_tranche_review WHERE tenant_id='{tid}';"))
    print("pending:", kata.psql(f"SELECT coalesce(json_agg(json_build_object('id',id,'gate',gate,'target',meta->>'target','desc',meta->>'description') ORDER BY created_at),'[]'::json)::text FROM approval WHERE tenant_id='{tid}' AND status='pending';")[:1200])
    print("decision kinds:", kata.psql(f"SELECT string_agg(decided_by_kind || '=' || n, ', ') FROM (SELECT decided_by_kind, count(*) n FROM approval_decision WHERE tenant_id='{tid}' GROUP BY decided_by_kind) s;"))
    print("approval status:", kata.psql(f"SELECT string_agg(status || '=' || n, ', ') FROM (SELECT status, count(*) n FROM approval WHERE tenant_id='{tid}' GROUP BY status) s;"))
    print("board:", kata.psql(f"SELECT coalesce(json_agg(json_build_object('key',key,'status',status)),'[]'::json)::text FROM governance_body WHERE tenant_id='{tid}';"))
    print("prog baselines:", kata.psql(f"SELECT coalesce(json_agg(json_build_object('kind',kind,'approved',approved_by IS NOT NULL)),'[]'::json)::text FROM programme_baseline WHERE tenant_id='{tid}';"))
    print("delegation doc:", kata.psql(f"SELECT json_build_object('id',id,'category',category,'published',published_at IS NOT NULL,'publishable',publishable,'project',project_id)::text FROM document WHERE tenant_id='{tid}' AND id='01a2c278-a2b2-7579-a57b-c6030dd7150f';"))
    print("platform docs by category:", kata.psql(f"SELECT string_agg(cat || '=' || n, ', ' ORDER BY cat) FROM (SELECT coalesce(category,'null') cat, count(*) n FROM document WHERE tenant_id='{tid}' AND project_id='01a232e3-e70e-78b4-b62f-38f5e1582966' AND published_at IS NOT NULL AND status='active' GROUP BY category) s;"))
    print("tranche-review docs:", kata.psql(f"SELECT count(*) FROM document WHERE tenant_id='{tid}' AND category='tranche-review' AND published_at IS NOT NULL AND status='active';"))
    print("published docs total:", kata.psql(f"SELECT count(*) FROM document WHERE tenant_id='{tid}' AND published_at IS NOT NULL AND status='active';"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
