"""The CI tooling package: one clock, one result schema, one gh/git layer.

Workflow entrypoints stay at their published paths (`scripts/ci/ci_timing.py`,
`scripts/ci/merge_verdict.py`); those files are shims that delegate here. The package is run as
`PYTHONPATH=scripts/ci python3 -m conveyor_ci <command>`.

The rule this package enforces on itself: no `sys.path` manipulation, no implicit network in a
check, and every date-dependent decision takes an injected `--now`.

Python floor: the package targets 3.14.6+ (`ruff.toml` py314, `ty.toml` 3.14, `.python-version`),
and its own CI runs it under uv with a 3.14 interpreter. The modules also stay parse-compatible
with the system `python3` (3.12) that the legacy design-pack / gate-affected harnesses invoke
until those sites move to uv, so do not introduce syntax the older interpreter cannot parse.
"""

__all__ = ["clock", "ghx", "gitx", "report", "timing", "verdict"]
__version__ = "0.1.0"
