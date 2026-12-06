// The suite's budgets scale with the renderer, not with the developer's machine. The CI runner
// has no GPU, so Chrome falls back to ANGLE/SwiftShader and every frame is shaded on the CPU:
// #1482's first run measured 6–16 s per protocol call, and every failure in it was a timeout.
// A spec keeps its local budget and multiplies it here, so the same assertions hold on both
// machines without a second copy of the suite.
//
// E2E_TIMEOUT_SCALE overrides the factor; CI alone implies 6.
export const SLOW = Number(process.env.E2E_TIMEOUT_SCALE ?? (process.env.CI ? 6 : 1));

/** `t(20_000)` — the same budget, stretched for the machine actually running the suite. */
export const t = (ms: number): number => Math.round(ms * SLOW);
