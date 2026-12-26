//! R20-R of the research capability (`docs/plans/research-capability/PLAN.md` § R20-R; the
//! canonical-hash leftover of the session-8 source-delta register; tracking issue #3423): the
//! released canonical JSON/hash profile.
//!
//! Every research hash — an analysis manifest, an output manifest, an evidence snapshot, a
//! canonical counts hash — is computed with one versioned profile pinned in the manifests and
//! outputs it governs:
//!
//! * `PROFILE_ID` / `PROFILE_VERSION` — the profile identity a manifest or output records in
//!   its `hash_profile` block (`{"id","version"}` from [`pin`]);
//! * the canonicalisation — the RFC 8785 subset of `conveyor_domain::compare::canonical_json`
//!   (object keys sorted by UTF-16 code unit, no whitespace, `serde_json` string escaping and
//!   number rendering) hashed with SHA-256 lowercase hex ([`content_hash`]);
//! * conformance fixtures — fixed values with their exact canonical JSON and digest
//!   ([`run_conformance_fixtures`] recomputes every one; a change to the canonicaliser that
//!   moves a fixture is a profile version change, never a silent edit).
//!
//! @verify=R20.18 the canonical-hash profile id and version are pinned in the snapshot,
//! analysis-manifest and output-manifest hashes and its conformance fixtures pass.

use conveyor_domain::compare::{canonical_json, content_hash};
use serde_json::{Value, json};

/// The released profile id.
pub const PROFILE_ID: &str = "conveyor.research.canonical_hash";
/// The released profile version.
pub const PROFILE_VERSION: u32 = 1;
/// The digest algorithm.
pub const HASH_ALGORITHM: &str = "sha256";
/// The canonicalisation the profile pins.
pub const CANONICALISATION: &str = "RFC 8785 subset: object keys sorted by UTF-16 code \
                                    unit, no whitespace, serde_json string escaping and number \
                                    rendering";
/// What the profile is pinned in.
pub const PROFILE_PINS: [&str; 3] = [
    "research_evidence_snapshot",
    "research_analysis_manifest",
    "research_output_manifest",
];

/// One conformance fixture: a value, its exact canonical JSON and its SHA-256 digest.
#[derive(Clone, Debug)]
pub struct HashFixture {
    /// Fixture name.
    pub name: &'static str,
    /// The value to canonicalise and hash.
    pub value: Value,
    /// The exact canonical JSON of `value`.
    pub canonical: &'static str,
    /// The SHA-256 (lowercase hex) of `canonical`.
    pub sha256: &'static str,
}

/// The conformance fixtures of profile version 1.
pub fn fixtures() -> Vec<HashFixture> {
    vec![
        HashFixture {
            name: "sorted_keys",
            value: json!({"b": 2, "a": 1}),
            canonical: "{\"a\":1,\"b\":2}",
            sha256: "43258cff783fe7036d8a43033f830adfc60ec037382473548ac742b888292777",
        },
        HashFixture {
            name: "nested_nulls_arrays",
            value: json!({
                "schema": "conveyor.research.hash_fixture/1",
                "nested": {"a": null, "z": []},
                "n": 3
            }),
            canonical: "{\"n\":3,\"nested\":{\"a\":null,\"z\":[]},\"schema\":\"conveyor.research.hash_fixture/1\"}",
            sha256: "f74ce6587fda25c02651bed4d75d6879730b6e0ae2db386a4fe32f4a8434b919",
        },
        HashFixture {
            name: "array_order_kept",
            value: json!([3, 1, 2]),
            canonical: "[3,1,2]",
            sha256: "51bda7ab4e44726cde71fcb6e4b515357059bb6b6dd5146d1fc50f73f11678c6",
        },
        HashFixture {
            name: "empty_object",
            value: json!({}),
            canonical: "{}",
            sha256: "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a",
        },
        HashFixture {
            name: "empty_array",
            value: json!([]),
            canonical: "[]",
            sha256: "4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945",
        },
        HashFixture {
            name: "unicode_text",
            value: json!({"quote": "reduced admissions \u{2014} 20%"}),
            canonical: "{\"quote\":\"reduced admissions \u{2014} 20%\"}",
            sha256: "0301532d99f3c643f118795dd29c34f66ec2968d1cb0a8b369727785829868f7",
        },
    ]
}

/// The released profile definition: identity, algorithm, canonicalisation, pins and the
/// fixture list.
pub fn profile_definition() -> Value {
    json!({
        "id": PROFILE_ID,
        "version": PROFILE_VERSION,
        "algorithm": HASH_ALGORITHM,
        "canonicalisation": CANONICALISATION,
        "pins": PROFILE_PINS,
        "fixtures": fixtures()
            .iter()
            .map(|fixture| json!({
                "name": fixture.name,
                "canonical": fixture.canonical,
                "sha256": fixture.sha256,
            }))
            .collect::<Vec<_>>(),
    })
}

/// The canonical hash of the profile definition itself (the released profile hash).
pub fn profile_hash() -> String {
    content_hash(&profile_definition())
}

/// The `hash_profile` block pinned in a manifest or output: the profile id and version.
pub fn pin() -> Value {
    json!({
        "id": PROFILE_ID,
        "version": PROFILE_VERSION,
    })
}

/// Whether a recorded (profile id, version) pair is this released profile.
pub fn verify_profile(profile_id: &str, profile_version: u32) -> bool {
    profile_id == PROFILE_ID && profile_version == PROFILE_VERSION
}

/// The profile-pinned hash of one value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileHash {
    /// The profile id that produced the hash.
    pub profile_id: String,
    /// The profile version that produced the hash.
    pub profile_version: u32,
    /// The SHA-256 (lowercase hex) of the canonical JSON of the value.
    pub sha256: String,
    /// The byte length of the canonical JSON.
    pub canonical_bytes: usize,
}

/// Hash one value under the released profile.
pub fn hash_value(value: &Value) -> ProfileHash {
    let canonical = canonical_json(value);
    ProfileHash {
        profile_id: PROFILE_ID.to_owned(),
        profile_version: PROFILE_VERSION,
        sha256: content_hash(value),
        canonical_bytes: canonical.len(),
    }
}

/// Recompute every conformance fixture: the canonical form must equal the recorded string and
/// its SHA-256 must equal the recorded digest. Returns the number of fixtures checked, or the
/// first drift named.
pub fn run_conformance_fixtures() -> Result<usize, String> {
    let mut checked = 0usize;
    for fixture in fixtures() {
        let canonical = canonical_json(&fixture.value);
        if canonical != fixture.canonical {
            return Err(format!(
                "fixture {}: canonical form drift: expected {}, got {canonical}",
                fixture.name, fixture.canonical
            ));
        }
        let digest = content_hash(&fixture.value);
        if digest != fixture.sha256 {
            return Err(format!(
                "fixture {}: sha256 drift: expected {}, got {digest}",
                fixture.name, fixture.sha256
            ));
        }
        checked += 1;
    }
    Ok(checked)
}

/// The result of [`verify`], reported by `research.hash_profile_verify`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HashVerification {
    /// The profile id verified against.
    pub profile_id: String,
    /// The profile version verified against.
    pub profile_version: u32,
    /// The SHA-256 of the value under the profile.
    pub sha256: String,
    /// The expected hash supplied, when any.
    pub expected_hash: Option<String>,
    /// Whether the computed hash equals the expected hash (true when none was supplied).
    pub matches: bool,
    /// The conformance fixtures checked.
    pub conformance_fixtures: usize,
    /// True when the profile is known, the fixtures pass and (when supplied) the hash matches.
    pub verified: bool,
}

/// Verify a value against the released profile: the named (id, version) must be the released
/// profile, every conformance fixture must pass, and the recomputed SHA-256 must equal
/// `expected_hash` when one is supplied.
pub fn verify(
    value: &Value,
    profile_id: &str,
    profile_version: u32,
    expected_hash: Option<&str>,
) -> Result<HashVerification, String> {
    if !verify_profile(profile_id, profile_version) {
        return Err(format!(
            "unknown hash profile {profile_id} version {profile_version}; the released profile is \
             {PROFILE_ID} version {PROFILE_VERSION}"
        ));
    }
    let conformance_fixtures = run_conformance_fixtures()?;
    let hashed = hash_value(value);
    let matches = match expected_hash {
        Some(expected) => expected == hashed.sha256,
        None => true,
    };
    Ok(HashVerification {
        profile_id: hashed.profile_id,
        profile_version: hashed.profile_version,
        sha256: hashed.sha256,
        expected_hash: expected_hash.map(str::to_owned),
        matches,
        conformance_fixtures,
        verified: matches,
    })
}
