//! Studio project settings loudness contract at the public boundary.
//!
//! @verify=RES-1.2 — out-of-range loudness/true-peak values and a true peak at or below the
//!   loudness target are refused; the default `-14`/`-1` settings remain valid.

use conveyor_actions::studio::project::ProjectSettings;

// @verify=RES-1.2
#[test]
fn loudness_contract_bounds_and_pairing() {
    assert_eq!(ProjectSettings::default().validate(), Ok(()));

    let too_loud = ProjectSettings {
        loudness_lufs: -4.0,
        ..Default::default()
    };
    assert_eq!(
        too_loud.validate(),
        Err("loudness_lufs must be finite and within -70..=-5".to_owned())
    );

    let peak_too_low = ProjectSettings {
        true_peak_db: -10.0,
        ..Default::default()
    };
    assert_eq!(
        peak_too_low.validate(),
        Err("true_peak_db must be finite and within -9..=0".to_owned())
    );

    let peak_positive = ProjectSettings {
        true_peak_db: 0.5,
        ..Default::default()
    };
    assert_eq!(
        peak_positive.validate(),
        Err("true_peak_db must be finite and within -9..=0".to_owned())
    );

    let peak_not_above_loudness = ProjectSettings {
        loudness_lufs: -5.0,
        true_peak_db: -6.0,
        ..Default::default()
    };
    assert_eq!(
        peak_not_above_loudness.validate(),
        Err("true_peak_db must be above loudness_lufs".to_owned())
    );

    let peak_equal_loudness = ProjectSettings {
        loudness_lufs: -6.0,
        true_peak_db: -6.0,
        ..Default::default()
    };
    assert_eq!(
        peak_equal_loudness.validate(),
        Err("true_peak_db must be above loudness_lufs".to_owned())
    );

    let boundary = ProjectSettings {
        loudness_lufs: -70.0,
        true_peak_db: -9.0,
        ..Default::default()
    };
    assert_eq!(boundary.validate(), Ok(()));
}
