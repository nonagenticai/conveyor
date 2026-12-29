#!/usr/bin/env node
/**
 * p32-refusal.cjs — wait for the Doing wall's refusal before reading the toast (#1915).
 *
 * The refusal is written by `mutate()` after its IndexedDB transaction resolves, so a fixed
 * sleep reads an empty toast on a loaded shard (measured 2026-12-08 on the design-pack gate:
 * `FAIL P3.2 Doing refuses an unready spec: the refusal did not name the rule`).
 *
 * The wait is bounded and never throws: the assertion that follows is the gate, so a timeout
 * leaves the toast exactly as it was and the assertion fails naming the text it actually read.
 * That keeps the failure message useful instead of replacing it with a Playwright timeout.
 */
"use strict";

/** The rule a refusal must name, in either the domain phrase or the machine code. */
const REFUSAL = /Definition of Ready is unmet|422 work_package_dor_unmet/;

/**
 * Wait for the refusal toast, bounded, then read it.
 *
 * @param {object} page a Playwright page
 * @param {{timeoutMs?: number, pattern?: RegExp}} [options]
 * @returns {Promise<string>} the toast text; empty when the wait timed out
 */
async function waitForRefusal(page, options = {}) {
  const { timeoutMs = 5000, pattern = REFUSAL } = options;
  await page
    .waitForFunction(
      (source) => new RegExp(source).test(document.querySelector("#toast")?.textContent || ""),
      pattern.source,
      { timeout: timeoutMs },
    )
    .catch(() => {});
  return page.evaluate(() => document.querySelector("#toast")?.textContent || "");
}

module.exports = { REFUSAL, waitForRefusal };
