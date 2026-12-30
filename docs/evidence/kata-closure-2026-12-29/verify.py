"""Read-only per-project read-back of the kata D13 closure chain.

Run after the live closure (operator path from CONVEYOR_SSH_KEY/CONVEYOR_HOST); prints one
OK/CHECK line per closed project and ALL_OK. Never writes to the database.
"""
import json
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import kata  # noqa: E402


def main():
    tid = kata.TENANT_ID
    ids = {
        "GEMBA-WALK": "01a232e3-e6ea-7774-90d3-8d77569325eb", "PLATFORM": "01a232e3-e70e-78b4-b62f-38f5e1582966",
        "S04": "01a232e3-e362-7520-b75a-0cb3d9c70f07", "T3": "01a232e3-e548-76bd-967e-ebb1c45226a3",
        "T18": "01a232e3-e68d-7883-a972-21611878f466", "S06": "01a232e3-e3a6-7a0e-b511-a9020dea600f",
        "T19F": "01a232e3-e6b1-71b9-b4e8-4f3462b27da5", "S15": "01a232e3-e492-71ea-85d4-3710c6a029d7",
        "S19": "01a232e3-e4d4-7647-a4bd-b445f93f775a", "S18": "01a232e3-e4c3-76ce-a2c7-5d304c051fa7",
        "T20": "01a232e3-e6c3-78ec-bd6d-3311976f9b93", "S14": "01a232e3-e480-7943-a5fb-f9256695a51b",
    }
    allok = True
    for k, pid in ids.items():
        p = kata.psql(f"SELECT coalesce(json_build_object('key',key,'status',status,'id',id), '{{}}'::json)::text FROM project WHERE tenant_id='{tid}' AND id='{pid}';")
        p = json.loads(p)
        charter = kata.psql(f"SELECT count(*) FROM governed_asset WHERE tenant_id='{tid}' AND project_id='{pid}' AND kind='charter' AND status='approved';")
        baselines = json.loads(kata.psql(f"SELECT coalesce(json_agg(json_build_object('kind',kind,'approved',approved_by IS NOT NULL)),'[]'::json)::text FROM project_baseline WHERE tenant_id='{tid}' AND project_id='{pid}';"))
        change = kata.psql(f"SELECT count(*) FROM project_register_item WHERE tenant_id='{tid}' AND project_id='{pid}' AND kind='change' AND status='approved';")
        deliv = kata.psql(f"SELECT count(*) FROM wbs_node WHERE tenant_id='{tid}' AND project_id='{pid}' AND kind='deliverable' AND status='accepted';")
        regs = json.loads(kata.psql(f"SELECT coalesce(json_agg(DISTINCT kind),'[]'::json)::text FROM project_register_item WHERE tenant_id='{tid}' AND project_id='{pid}' AND kind IN ('risk','issue','assumption','dependency') AND status NOT IN ('archived','closed','cancelled','retired');"))
        contract = kata.psql(f"SELECT count(*) FROM architecture_contract WHERE tenant_id='{tid}' AND project_id='{pid}' AND kind='delivery_contract' AND status='live';")
        review = json.loads(kata.psql(f"SELECT coalesce(json_agg(json_build_object('level',level,'by',reviewed_by)),'[]'::json)::text FROM architecture_compliance_review WHERE tenant_id='{tid}' AND project_id='{pid}';"))
        docs = kata.psql(f"SELECT count(*) FROM document WHERE tenant_id='{tid}' AND project_id='{pid}' AND published_at IS NOT NULL AND status='active';")
        authors = json.loads(kata.psql(f"SELECT coalesce(json_agg(DISTINCT created_by),'[]'::json)::text FROM document WHERE tenant_id='{tid}' AND project_id='{pid}' AND published_at IS NOT NULL AND status='active';"))
        closure = json.loads(kata.psql(f"SELECT coalesce(json_build_object('status',a.status,'human',EXISTS(SELECT 1 FROM approval_decision ad WHERE ad.approval_id=a.id AND ad.decision='approve' AND ad.decided_by_kind='human'),'deleg',a.meta->>'delegation_ref'='01a2c278-a2b2-7579-a57b-c6030dd7150f','req_by',a.requested_by), '{{}}'::json)::text FROM approval a WHERE a.tenant_id='{tid}' AND a.project_id='{pid}' AND a.gate='closure' ORDER BY a.created_at DESC LIMIT 1;"))
        asset = kata.psql(f"SELECT coalesce((SELECT status FROM governed_asset WHERE tenant_id='{tid}' AND project_id='{pid}' AND kind='closure' ORDER BY created_at DESC LIMIT 1),'none');")
        closegate = json.loads(kata.psql(f"SELECT coalesce(json_build_object('status',a.status,'human',EXISTS(SELECT 1 FROM approval_decision ad WHERE ad.approval_id=a.id AND ad.decision='approve' AND ad.decided_by_kind='human'),'target',a.meta->>'target'), '{{}}'::json)::text FROM approval a WHERE a.tenant_id='{tid}' AND a.project_id='{pid}' AND a.gate='projects.close' ORDER BY a.created_at DESC LIMIT 1;"))
        row = dict(key=k, status=p.get('status'), charter=int(charter), baselines=baselines, change=int(change),
                   deliv=int(deliv), regs=regs, contract=int(contract), review=review, docs=int(docs),
                   authors=authors, closure=closure, asset=asset, closegate=closegate)
        # PLATFORM additionally carries the standing delegation decision document (22 outputs + 1).
        expected_docs = (23,) if k == "PLATFORM" else (18, 22)
        ok = (row['status'] == 'archived' and row['charter'] == 1 and row['change'] >= 1 and row['deliv'] >= 1
              and row['contract'] >= 1 and len(row['regs']) >= 4 and len(row['review']) >= 1
              and row['review'][0]['level'] == 'compliant' and row['docs'] in expected_docs
              and row['closure'].get('status') == 'approved' and row['closure'].get('human') and row['closure'].get('deleg')
              and row['asset'] == 'approved' and row['closegate'].get('status') == 'approved'
              and row['closegate'].get('human') and row['closegate'].get('target') == f"project/{pid}/close"
              and len(row['baselines']) == 3 and all(b['approved'] for b in row['baselines'])
              and any(a and a != row['closure'].get('req_by') for a in row['authors']))
        if not ok:
            allok = False
        print(('OK   ' if ok else 'CHECK'), k, json.dumps(row))
    print("ALL_OK", allok)
    return 0 if allok else 1


if __name__ == "__main__":
    sys.exit(main())
