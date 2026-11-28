# Evidence — tranche-9 lesson re-proposed

Proposes the tranche-9 lesson against the re-created `retro` cadence row. The lesson is the S20
manifest/record contradiction: a project whose record says `closed` while its acceptance manifest
pins it `active` cannot be reworked green, because `check_project` fails the pin as P0 and
`closes_project` returns false, so the closure review the register demands can never be published.
Its evidence is `scripts/verify-project.py#check_project` and `acceptance/programme/S20.toml`.
