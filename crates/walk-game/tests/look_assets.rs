// @verify=redo-1505 — the look contract is re-proven at the package head (#1656 P9).
//! The committed LOOK-3 bake is the game's real surface set. These tests fail if an output
//! drifts from its manifest, if a licence or source is missing, or if the sky container stops
//! matching the layout the runtime parses. They run natively (no renderer) in the bevy.yml
//! test job; `scripts/walk-game/look-assets.py verify` is the same check for the shell.

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use walk_game::model::skycube;

fn look_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/assets/look")
}

fn manifest() -> serde_json::Value {
    let text = std::fs::read_to_string(look_dir().join("manifest.json"))
        .expect("the committed look manifest exists");
    serde_json::from_str(&text).expect("the manifest is valid JSON")
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[test]
fn every_entry_records_its_source_licence_and_output() {
    let manifest = manifest();
    let assets = manifest["assets"].as_array().expect("assets array");
    assert!(assets.len() >= 17, "only {} assets", assets.len());
    for entry in assets {
        let id = entry["id"].as_str().expect("id");
        for field in [
            "path",
            "sourceUrl",
            "licence",
            "author",
            "sha256",
            "sourceSha256",
        ] {
            let value = entry[field].as_str().unwrap_or("");
            assert!(!value.is_empty(), "{id}: {field} is empty");
        }
        assert!(
            entry["path"].as_str().unwrap().starts_with("look/"),
            "{id}: the runtime path is under look/"
        );
        assert!(
            matches!(entry["licence"].as_str().unwrap(), "CC0-1.0" | "OFL-1.1"),
            "{id}: unexpected licence"
        );
    }
}

#[test]
fn the_manifest_names_the_full_look_contract() {
    // The verifier's `LOOK_CONTRACT` pins these ids; this test pins the manifest the game
    // ships, so an entry cannot leave the bake by leaving the manifest with it.
    let expected = [
        "backdrop/skyline.jpg",
        "fonts/Barlow-Regular.ttf",
        "fonts/BarlowCondensed-SemiBold.ttf",
        "fonts/DMSerifDisplay-Regular.ttf",
        "fonts/OFL-DMSerifDisplay.txt",
        "fonts/OFL.txt",
        "models/palm.glb",
        "sky/sky.walkcube",
        "textures/plaster_albedo.jpg",
        "textures/plaster_mr.jpg",
        "textures/plaster_normal.jpg",
        "textures/terrazzo_albedo.jpg",
        "textures/terrazzo_mr.jpg",
        "textures/terrazzo_normal.jpg",
        "textures/wood_albedo.jpg",
        "textures/wood_mr.jpg",
        "textures/wood_normal.jpg",
        "ui/header.jpg",
        "ui/wordmark.jpg",
    ];
    let manifest = manifest();
    let assets = manifest["assets"].as_array().expect("assets array");
    let mut ids: Vec<&str> = assets
        .iter()
        .map(|entry| entry["id"].as_str().expect("id"))
        .collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        Vec::from(expected),
        "the manifest names exactly the delivered set, with no duplicate"
    );

    for entry in assets {
        let id = entry["id"].as_str().unwrap();
        assert_eq!(
            entry["path"].as_str().unwrap(),
            format!("look/{id}"),
            "{id}: the runtime path is derived from the id"
        );
    }

    // LOOK.6.1 proves the grade live; the manifest must name every feature so the
    // offline contract and the browser cannot disagree on what was delivered.
    let grade = manifest["grade"].as_object().expect("grade object");
    assert_eq!(grade.len(), 7, "the grade names exactly seven features");
    for feature in [
        "environment",
        "fog",
        "vignette",
        "chromaticAberration",
        "lensDistortion",
        "bloom",
    ] {
        assert_eq!(grade[feature], true, "{feature} is graded on");
    }
    assert_eq!(grade["tonemapping"], "aces_fitted");
}

#[test]
fn every_output_matches_its_committed_hash() {
    let manifest = manifest();
    for entry in manifest["assets"].as_array().unwrap() {
        let id = entry["id"].as_str().unwrap();
        let path = look_dir().join(id);
        let bytes = std::fs::read(&path).unwrap_or_else(|_| panic!("{id} is missing"));
        assert_eq!(
            bytes.len() as u64,
            entry["bytes"].as_u64().unwrap(),
            "{id}: byte count drifted"
        );
        assert_eq!(
            hex(&Sha256::digest(&bytes)),
            entry["sha256"].as_str().unwrap(),
            "{id}: hash drifted from the manifest"
        );
    }
}

#[test]
fn the_sky_cube_matches_the_runtime_layout() {
    let bytes = std::fs::read(look_dir().join("sky/sky.walkcube")).expect("sky cube");
    let layout = skycube::parse(&bytes).expect("a valid bake");
    assert_eq!(layout.specular_size, skycube::SPECULAR_SIZE);
    assert_eq!(layout.diffuse_size, skycube::DIFFUSE_SIZE);
    assert_eq!(layout.specular_levels, 7);
    let expected = skycube::HEADER_LEN
        + 6 * (64 * 64 + 32 * 32 + 16 * 16 + 8 * 8 + 4 * 4 + 2 * 2 + 1) * skycube::TEXEL_LEN
        + 6 * 16 * 16 * skycube::TEXEL_LEN;
    assert_eq!(bytes.len(), expected);
}

#[test]
fn the_surface_maps_are_512_px_jpegs() {
    for name in ["terrazzo", "plaster", "wood"] {
        for map in ["albedo", "normal", "mr"] {
            let path = look_dir().join(format!("textures/{name}_{map}.jpg"));
            let bytes = std::fs::read(&path).unwrap_or_else(|_| panic!("{path:?} missing"));
            assert_eq!(&bytes[..2], &[0xff, 0xd8], "{name}_{map}: not a JPEG");
            let (width, height) = jpeg_size(&bytes).expect("a JPEG frame header");
            assert_eq!((width, height), (512, 512), "{name}_{map}: dimensions");
        }
    }
}

#[test]
fn the_fonts_are_sfnt_files_and_the_palms_are_a_glb() {
    for font in [
        "Barlow-Regular.ttf",
        "BarlowCondensed-SemiBold.ttf",
        "DMSerifDisplay-Regular.ttf",
    ] {
        let bytes = std::fs::read(look_dir().join("fonts").join(font)).unwrap();
        assert!(
            bytes.starts_with(&[0x00, 0x01, 0x00, 0x00]) || bytes.starts_with(b"OTTO"),
            "{font}: not an sfnt"
        );
        assert!(bytes.len() > 10_000, "{font}: suspiciously small subset");
    }
    let palm = std::fs::read(look_dir().join("models/palm.glb")).unwrap();
    assert_eq!(&palm[..4], b"glTF", "palm is a binary glTF");
}

/// Reads a JPEG's frame dimensions from its SOF marker.
fn jpeg_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    while at + 9 < bytes.len() {
        if bytes[at] != 0xff {
            at += 1;
            continue;
        }
        let marker = bytes[at + 1];
        let length = u16::from_be_bytes([bytes[at + 2], bytes[at + 3]]) as usize;
        if matches!(marker, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf) {
            let height = u16::from_be_bytes([bytes[at + 5], bytes[at + 6]]) as u32;
            let width = u16::from_be_bytes([bytes[at + 7], bytes[at + 8]]) as u32;
            return Some((width, height));
        }
        at += 2 + length;
    }
    None
}
