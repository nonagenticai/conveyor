# ARCH-MODEL — authored companion evidence

Offline authoring record prepared 2026-12-29: the project manifest and its companion
model/binding in `docs/architecture/arch-model/` were authored from the project's approved
diagram row in the committed design pack (ARCH-MODEL — Solution Concept) and its approved
capability entries C-18 Strategy and motivation modelling and C-19 Architecture governance and
compliance. No live publish, approval or row change was made; the live rows stay as recorded in
the pack and the offline check output is saved beside this file as `check-local.txt`.

Local verification (2026-12-29): `python3 -I scripts/model-artefacts.py --check --project
ARCH-MODEL` returns `check ARCH-MODEL: ok` (exit 0; recorded in `check-local.txt`), and
`python3 -I scripts/model-artefacts.py --coverage --complete` exits 0.
