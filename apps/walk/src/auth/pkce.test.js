import assert from "node:assert/strict";
import test from "node:test";

import { base64url, challengeS256, randomString, sha256 } from "./pkce.js";

/** @param {Uint8Array} bytes @returns {string} */
function hex(bytes) {
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

// RFC 7636 appendix B: the verifier and the S256 challenge it must produce.
test("S256 matches the RFC 7636 vector", async () => {
  const verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
  assert.equal(
    await challengeS256(verifier),
    "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM",
  );
});

test("sha256 matches the FIPS 180-4 vectors (including multi-block input)", () => {
  const encode = (text) => new TextEncoder().encode(text);
  assert.equal(
    hex(sha256(encode(""))),
    "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  );
  assert.equal(
    hex(sha256(encode("abc"))),
    "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  );
  assert.equal(
    hex(sha256(encode("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"))),
    "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
  );
});

// @verify=walklogin.1 — S256 works without crypto.subtle on the plain-HTTP walk host.
// The deployed walk host is plain HTTP inside the cluster: a non-secure context has no
// `crypto.subtle`, and the ?signin=1 redirect must still build the S256 challenge.
test("S256 works in an insecure context without crypto.subtle", async () => {
  const original = Object.getOwnPropertyDescriptor(globalThis, "crypto");
  const getRandomValues = globalThis.crypto.getRandomValues.bind(globalThis.crypto);
  Object.defineProperty(globalThis, "crypto", {
    configurable: true,
    value: { getRandomValues },
  });
  try {
    assert.equal(globalThis.crypto.subtle, undefined);
    const verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
    assert.equal(
      await challengeS256(verifier),
      "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM",
    );
    assert.match(randomString(16), /^[A-Za-z0-9_-]+$/);
  } finally {
    if (original) Object.defineProperty(globalThis, "crypto", original);
  }
});

test("base64url has no padding and no URL-unsafe characters", () => {
  const encoded = base64url(new Uint8Array([251, 255, 254, 0, 1, 2]));
  assert.doesNotMatch(encoded, /[+/=]/);
});

test("randomString is URL-safe and distinct", () => {
  const first = randomString(32);
  const second = randomString(32);
  assert.notEqual(first, second);
  assert.match(first, /^[A-Za-z0-9_-]+$/);
  assert.ok(first.length >= 32);
});
