# Deferred ADRs

The ADRs in this directory are the accepted decision records of work packages A (#2113) and B
(#2124) as they stood before promotion. They are **deferred copies**: the live records now live
under `docs/decisions/` (0029-0031) after #2139 landed them on main; the merqi block behind
#2104 cleared when #2104 closed on 2026-12-13.

The decision text in the live files is authoritative. These copies are kept because the generated
docs index (`docs/design/docs/documents.json`) still names them; `scripts/seed-adr-register.py`
does not scan this subdirectory, so the register counts each live ADR once. Delete a file here only
together with a regenerated docs index that no longer names it.
