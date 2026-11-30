# User stories — T14 Estate toolkits (retrospective, 2026-11-28)

## Personas

The programme operator who must show that every estate service is called through the governed path; the job author who binds a tool to a scheduled run; the platform owner at T13 who owns the broker, the effect classes and the credential profiles; and the retirement owner who reads the zero-use report to decide what leaves the estate. The live closure review (`01a21ca3-bfd4-739f-828d-4972d2b801ea`, 2026-11-27) is written for the same four readers.

## Stories

- As a job author, I want to call an estate service as a toolkit tool through `tools.call`, so that the call leaves one `tool_call` row and my job never holds the service credential.
- As the programme operator, I want a toolkit to count as published only after a live probe and one live call, so that an unproven toolkit cannot be presented as available.
- As the scientific-compute owner, I want `scientific_processor` scaled up only for its probe and call and scaled back afterwards, so that scarce host compute is not left running.
- As the platform owner, I want a zero-use report over the call ledger, so that an unused toolkit has a recorded exit path rather than an opinion.
- As the operator, I want a backend outage to unbind new runs while in-flight runs finish, so that an outage cannot corrupt work already in flight.

## Scenarios

S1 a published toolkit is probed and called once, and the `tool_call` row and destination answer exist; S2 `scientific_processor` is scaled up for its probe and call and scaled back with both receipts; S3 the 30-day zero-use report names every published tool's call count including zero; S4 an outage probe disables the binding and a new call is refused before any network call while an in-flight run finishes; S5 the toolkit binding is the only path and no direct service call exists in the record. The gate is the SPEC_V2 §12 T14 row, scored by `acceptance/programme/T14.toml`.

## Verify

`python3 scripts/verify-project.py --project T14` on a live snapshot; the checked-in receipts under `docs/evidence/t14/live/2026-11-26/` (`01-probe.json`, `14-call-*.json`, `02b-zero-use-after.json`, `32-probe-outage-2.json`, `33-call-outage-2.json`, `23-`…`34-scale-*.log`); `crates/actions/tests/t14_live_receipts.rs` (one probe and one call per published seed toolkit), `estate_toolkits.rs` (publication and the write-tool verification contract) and `tool_platform.rs` (the verdict and outage rules); and the live closure review's clause-by-clause table (`documents.get 01a21ca3-bfd4-739f-828d-4972d2b801ea`). The closure records S2 as open item 1, not waived.
