# conveyor proof toolchain

One reproducible container pin for extracting pure Rust functions to Lean:
a Rust nightly with `rustc-dev` (Charon is a rustc driver), OCaml/opam (Aeneas),
Lean (Aeneas' Lean backend), Charon and Aeneas at one mutually-pinned set.

## Pins

| Component | Pin | Where it comes from |
|---|---|---|
| Aeneas | `b89ab1eb38812ae8d668fae9974bbb92ca3eb37f` (2026-12-11) | chosen upstream commit |
| Charon | `f981ec142c425fd41aa6b1087112af0cb55c9409` (2026-12-11) | that Aeneas commit's `charon-pin` |
| Lean | `leanprover/lean4:v4.36.0` | that Aeneas commit's `backends/lean/lean-toolchain` |
| Rust nightly | `nightly-2026-11-25` | that Charon commit's `charon/rust-toolchain` |
| mathlib | `v4.36.0`, rev `fc4f59e577feb1a4956671bc04ac18aaaf8cd842` | Aeneas `backends/lean/lake-manifest.json` |
| OCaml | `5.3.0` | Aeneas `README.md` build instructions |

The Charon commit is the one named by the Aeneas `charon-pin`; the two are not
mixed. Measured 2026-12-11.

## Two commands

From the repo root:

```bash
bash proof/scripts/build.sh   # build the image (toolchains + Charon/Aeneas binaries)
bash proof/scripts/check.sh   # resolve mathlib and run `lake build` on the host mount
```

`build.sh` prints the local image digest. `check.sh` runs the image with the
repo's `proof/` directory bind-mounted at `/proof`, copies the image's Aeneas
Lean backend sources into `proof/aeneas-lean`, then runs `lake update`,
`lake exe cache get` and `lake build`. `proof/lakefile.lean` requires the
`aeneas` package from that copied directory; `proof/Proof.lean` imports
`Aeneas` and checks `example : True := trivial`.

## Where the Lean toolchain and package cache live

On the **host**, not in the image. The Docker Desktop VM here is 36.6 GB with
roughly 4–9 GB free, already holding ~20 GB of estate images. mathlib's cache is
9,117 files; decompressing it inside the image exhausted the VM
(`No space left on device`, 4,631 failures). Even materialising the Lean
toolchain as an image layer ran the VM out of space during extraction. So the
image deliberately contains **no Lean toolchain, no mathlib cache and no built
Lean library** — only the Rust/OCaml/elan toolchains, the Charon and Aeneas
binaries, and the Aeneas Lean backend sources at `/opt/aeneas/backends/lean`.

Because `proof/` is bind-mounted and `ELAN_HOME` is redirected under it, the
Lean toolchain (`proof/.elan`), the mathlib checkout (`proof/.lake/packages`),
its cache and every `.olean` land on the host disk, which has hundreds of GB
free. The first `check.sh` run downloads the toolchain and mathlib and is slow;
later runs reuse `proof/.elan` and `proof/.lake`.

## Boundary

Extraction proves pure decision logic only. I/O, database access and the clock
are not modelled by this toolchain and remain execution evidence.

## Extraction

`crates/proof-core` (`conveyor-proof-core`, no dependencies) is translated to
Lean by Charon → Aeneas. The generated sources are committed so a theorem can
be stated over the extracted definition rather than a hand copy. Nothing is
built into the image; both commands run with the worktree bind-mounted.

Run from the repo root (the `$PWD` mount is the worktree, `/work` inside):

```bash
# 1. Charon: extract the shipped crate to `.llbc`. The extraction is scoped to
#    the inherent `Step` items the proof is about; see "Dropped" below.
docker run --rm -v "$PWD:/work" -w /work conveyor-proof:local bash -lc 'cd /work && \
  charon cargo --preset=aeneas \
    --dest-file /work/proof/extracted/proof_core.llbc \
    --start-from "conveyor_proof_core::Step::requires" \
    --start-from "conveyor_proof_core::Step::ALL" \
    --start-from "conveyor_proof_core::Step::REQUIRED_FOR_CLOSURE" \
    --start-from "conveyor_proof_core::Step::as_str" \
    -- -p conveyor-proof-core'

# 2. Aeneas: translate the `.llbc` into Lean, written beside it on the host mount.
docker run --rm \
  -e HOME=/proof/home -e XDG_CACHE_HOME=/proof/.cache -e TMPDIR=/proof/.tmp \
  -v "$PWD/proof:/proof" -w /proof conveyor-proof:local \
  bash -lc 'aeneas -backend lean extracted/proof_core.llbc'
```

Charon drives `charon-driver` on the image's `nightly-2026-11-25` (the
toolchain the Charon build needs); the workspace's `rust-toolchain.toml`
(`1.100.0`) is what cargo auto-installs for the ordinary compile step first.

### Output

| Path | What |
|---|---|
| `proof/extracted/proof_core.llbc` | Charon's LLBC, 220 KB |
| `proof/extracted/ProofCore.lean` | Aeneas' Lean translation, 89 lines |

The file is `module`-level and imports only `Aeneas`; the Lean module is
`ProofCore`. `lakefile.lean` declares a default-target `lean_lib «ProofExtracted»`
with `srcDir := "extracted"`, so `lake build` elaborates it and it is imported
as `import ProofCore` (not `extracted.ProofCore`).

`lake build` result: `Build completed successfully (3616 jobs)`, with
`ProofCore` built in 3.8 s. `lake env lean` on a scratch file importing
`ProofCore` checks `Step.requires` and reduces `Step.requires Step.Branch` /
`Step.requires Step.Deploy` by `rfl`.

### Extracted API

Inside `namespace conveyor_proof_core`:

```lean
@[discriminant isize]
inductive Step where
| Branch : Step
| PullRequest : Step
| Ci : Step
| Merge : Step
| RollbackPlan : Step
| Deploy : Step
| LiveVerify : Step
| RollbackExercise : Step

def Step.requires (self : Step) : Result (Slice Step)   -- Aeneas.Std.Result / Aeneas.Std.Slice
def Step.ALL : Array Step 8#usize
def Step.REQUIRED_FOR_CLOSURE : Array Step 7#usize
def Step.as_str (self : Step) : Result Str
```

`Step` is a plain Lean inductive with eight nullary constructors. `ALL` and
`REQUIRED_FOR_CLOSURE` are emitted as fixed-size `Array`s (`8#usize` / `7#usize`),
marked `@[global_simps, irreducible]`; their element lists match the Rust
constants. `requires` is a total `match` returning `Result (Slice Step)`; the
`Result` wrapper is Aeneas' standard monadic translation, not a Rust error path.
The `[]` arm becomes `Array.to_slice (Std.Array.empty Step)`.

### Dropped / opaque

The extraction is `--start-from`-scoped to the inherent `Step` items
(`requires`, `as_str`, `ALL`, `REQUIRED_FOR_CLOSURE`) because a whole-crate
extraction does not elaborate against the pinned Aeneas Lean library:

- `impl FromStr for Step` calls `Iterator::find`, and Aeneas emits
  `core.iter.traits.iterator.Iterator.find.default` as an external axiom. The
  pinned `aeneas-lean` model has no `find` field on its `Iterator` structure, so
  `lake build` fails with `'find' is not a field of structure
  core.iter.traits.iterator.Iterator`. Scoping the extraction to the inherent
  impl removes the reference; the trait impls (`FromStr`, `Debug`, `Display`,
  `Clone`, `Copy`, `Hash`, `Eq`, `Ord`) are consequently **not** translated.
- No axioms or `opaque` definitions remain in the committed `ProofCore.lean`;
  it is all definitions over `Aeneas.Std` primitives.
- `Display`/`Debug`/`FromStr` string handling is not modelled here and is not
  part of the decision function the theorem covers.
