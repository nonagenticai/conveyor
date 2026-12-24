# Gate-remote PACK_DATA_REF re-measurement (conveyor#3479)

Measured 2026-12-23 on `main` at `2389a9f0e0` (#3465, base-pinned design-pack snapshot and
diff-scoped `gate-affected`).

## Verdict

**Moot.** On the current gate path `gate-affected.sh` check 1b does not use `PACK_DATA_REF`:
it runs `design-pack.sh --data` in pin mode with `PACK_DATA_PIN=1` and `PACK_BASE_SHA` set to the
diff's merge-base. The remote route does not forward `PACK_DATA_REF`, but forwarding it is not
needed and would work against pin mode (`install-design-pack-data.sh` refuses a branch ref under
`PACK_DATA_PIN=1`). No code was changed for `PACK_DATA_REF`; the separate bootstrap staging-ref
gap measured 2026-12-24 is recorded and fixed at the end of this note.

## Evidence 1 — the gate path names only the pin variables

```
$ grep -n 'PACK_DATA_REF\|PACK_DATA_PIN\|PACK_BASE_SHA' \
    scripts/ci/gate-affected.sh scripts/ci/gate-remote.sh scripts/ci/gate-remote-runner.sh \
    scripts/ci/gate-remote-full.sh scripts/ci/gate-remote-full-runner.sh .github/workflows/ci-public.yml
scripts/ci/gate-affected.sh:20:#       base commit via PACK_DATA_PIN=1/PACK_BASE_SHA (#3464; conveyor#3463);
scripts/ci/gate-affected.sh:754:# PACK_DATA_PIN=1 and PACK_BASE_SHA pinned to the base commit the diff is computed against (the
scripts/ci/gate-affected.sh:770:  PACK_DATA_PIN=1 PACK_BASE_SHA="$pin_base" bash scripts/ci/design-pack.sh --data
.github/workflows/ci-public.yml:990:          PACK_BASE_SHA: ${{ ... }}
.github/workflows/ci-public.yml:1094:          PACK_BASE_SHA: ${{ ... }}
.github/workflows/ci-public.yml:1193:          PACK_DATA_PIN: "1"
.github/workflows/ci-public.yml:1240:          PACK_DATA_PIN: "1"
.github/workflows/ci-public.yml:1324:          PACK_DATA_PIN: "1"
ci-public PACK_DATA_REF count: 0
```

`PACK_DATA_REF` appears in no gate or gate-remote script; it is the publisher dispatch input only
(`.github/workflows/design-pack-publish.yml`).

## Evidence 2 — existing offline tests at this HEAD (all exit 0)

```
$ bash scripts/ci/tests/design_pack_pin.sh;    echo $?   # DPPIN.1–DPPIN.5 ok  -> 0
$ bash scripts/ci/tests/design_pack_data.sh;   echo $?   # SNAPDATA.1–6, DOCS.1–3 ok -> 0
$ bash scripts/ci/tests/affected.sh;           echo $?   # GATEAFF.1/GATEAFF.2 ok -> 0
$ bash scripts/ci/tests/gate_remote.sh;        echo $?   # gate-remote.1–9, locks ok -> 0
$ bash scripts/ci/tests/gate_remote_pack.sh;   echo $?   # gatefix.1 ok -> 0
```

`GATEAFF.2` asserts check 1b invokes
`design-pack.sh --data PACK_DATA_PIN=1 PACK_BASE_SHA=<base>`.

## Evidence 3 — offline measurement of the route (temp sandboxes, no network)

**Gate check 1b environment** (throwaway repo, ambient `PACK_DATA_REF` exported):
run `gate-affected.sh --no-fetch --design-check` with a stub `design-pack.sh` recording env:

```
exit=0 calls=--data PACK_DATA_PIN=1 PACK_BASE_SHA=05bae680401b6293a6e0013ee5c7916314f6eea2 PACK_DATA_REF=refs/heads/design-pack-data
```

The gate exports `PACK_DATA_PIN=1` and `PACK_BASE_SHA=<merge-base>`; `PACK_DATA_REF` is neither
read nor unset by `gate-affected.sh`. The ssh wrapper (`gate-remote.sh`) passes only
`<repo> <head> <base> <main> <wait>` to the runner and forwards no `PACK_DATA_*` variable; the
remote runner sets only `BASE`, `HEAD` and `PACK_*` defaults from its own script.

## Observation — pin tags are not pushed to the remote host (measured, not fixed)

Distinct from `PACK_DATA_REF`: the remote route now runs the pin code path but the remote repo
never receives the pin tags. Measured with a local bare origin carrying
`refs/tags/design-pack-data-at/<base> -> <bundle>`, running `gate-remote.sh` against a local
non-bare host repo (`GATE_REMOTE_URL`):

```
wrapper exit=0
remote refs:
refs/gate/base d5d6e0d774e46d65234c7d33848a06a901f1e543
refs/gate/head 611e27cdc9a293f31020dcc3c428df1d33b62fda
refs/gate/main d5d6e0d774e46d65234c7d33848a06a901f1e543
refs/heads/design-pack-live be3390469482be163e8b3d9de8815e456839696f
pin tags pushed to remote: 0
```

In the remote checkout (no `origin` remote, pushed refs only):

```
$ PACK_BASE_SHA=<base> bash scripts/ci/resolve-design-pack-data.sh
exit=3 (no output)
$ PACK_DATA_PIN=1 PACK_BASE_SHA=<base> ... design-pack.sh build_pack (stubbed fetch/install/build)
remote wire calls:
fetch-design-pack
build-design-pack --no-fetch
remote stderr:
design-pack: no design-pack-data-at tag at or before the base — carrying the published ref's data half
```

Contrast: the same resolver in a local clone with `origin` and the tag:

```
local clone (with origin tags) resolve exit=0 bundle=864085c3c3d28733152ac59d409f7193eeeeac
no-origin no-tag checkout resolve exit=3
```

So a remote gate run does not install the base-pinned snapshot: it falls back to the carried
`design-pack-live` data half, while a local gate installs the `design-pack-data-at/<base>` bundle.
That divergence can change the check 1b verdict when the live pack differs from the base snapshot.
Follow-up candidate (not in this slice): push the base's pin tag (or fetch it on the host) in
`gate-remote.sh` / `gate-remote-full.sh`, or record the fallback in the gate log.

Also noted: `design-pack.sh` `materialise_design_pack_data` tests `PACK_DATA_REF` before
`PACK_DATA_PIN`; a locally exported `PACK_DATA_REF` would take precedence over pin mode in a
local check 1b (a branch ref is then refused fail-closed under `PACK_DATA_PIN=1`). Unsetting
`PACK_DATA_REF` in check 1b would make local and remote identical.

## 2026-12-24 follow-up — the pin bootstrap staging ref on the remote gate host (measured, fixed)

While the #3479 pin-bootstrap fallback was tested through the remote gate route, the gate host's
fresh checkout resolved the bootstrap bundle from the wrong commit:

```
check 1b: design-pack data — diff touches a design input; snapshot pinned to base 54be7927c
fetch-design-pack: pack from e17e5f3300c20c193d34f58ef944ef1f76036e70
design-pack: no design-pack-data-at tag at or before the base — installing the staging bundle refs/heads/design-pack-data as bootstrap
install-design-pack-data: installed the data and docs halves from refs/heads/design-pack-data (289b12db0b70015b1617db15457e72f78dc30de1)
```

`289b12db` is the 2026-12-18 bundle (2,203 outputs); the origin staging tip is `d63966eb`
(2026-12-23, 2,215 outputs). Measured on m1 (`~/gate/conveyor`): the gate host repo has **no
`origin` remote**, so `install-design-pack-data.sh`'s `git fetch origin refs/heads/design-pack-data`
fails and its fallback resolves the host's stale local `refs/heads/design-pack-data` (289b12db,
from provisioning). `gate-remote.sh` already pushes the current origin `design-pack-live` tip
(`gatefix.1`), but never pushed `design-pack-data`.

Fix: `scripts/ci/gate-remote.sh` and `scripts/ci/gate-remote-full.sh` now resolve
`refs/heads/design-pack-data` with the same origin-first rule (origin remote-tracking ref, else
local branch, else no ref) and push `+$DPD:refs/heads/design-pack-data`, so the remote gate host
installs the same 2,215-output staging bundle as CI and the local checkout. The pin bootstrap
resolves the staging tip to a commit and installs that commit in pin mode; it uses the freshly
fetched origin tracking ref when origin is reachable and the local `refs/heads/design-pack-data`
tip otherwise — never a stale remote-tracking ref on a no-origin host (m1 also carried a stale
`refs/remotes/origin/design-pack-data` at 289b12db). Pinned behaviour is covered by
`scripts/ci/tests/gate_remote_pack.sh` `@verify=gatefix.2` (origin tip wins over stale local,
local-only fallback, none created when neither resolves) and `design_pack_pin.sh` DPPIN.3; both
exit 0.
