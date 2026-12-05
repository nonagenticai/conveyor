# Study snapshot — 2026-12-05

`figures.json` is the evidence behind every live figure in
`docs/design/Program_Architecture_and_Benefits_Realization.md` §5. It carries the measured values,
the exact command, the deployed image and binary digests, the snapshot manifest's git sha and
migration, and the sha256 of the four source projections (`programme.json`, `msp.json`,
`architecture.json`, `artefacts.json`).

The raw snapshot (17 files, 36 MB) is **not** committed: it is the whole tenant projection, far
larger than the evidence it carries, and it includes the configuration and secrets projections.
The four hashes bind the figures to it; the binary digest and the manifest's git sha bind the
projection to the engine that produced it.

The snapshot was produced by the **deployed** binary, not a branch build: the live primary is at
migration 133 and the branch's four migrations (0135, 0136, 0140 and 0141) are not deployed until
this lane merges. The command is the one `scripts/snapshot-live.sh` runs; it was executed on the
control-plane host because the deployed binary is Linux and the primary listens on `127.0.0.1:5432`
there. The database URL came from a 0600 env file built from the pod's environment with only the
host rewritten; no URL or secret is recorded here.
