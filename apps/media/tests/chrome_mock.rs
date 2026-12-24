//! @verify=CHROME-MOCK.1 — every Chrome launch on macOS passes the keychain switches before the
//! positional URL, so authenticated recordings persist session cookies across browser processes
//! over SSH without an ad-hoc `CHROME_BIN` wrapper.

use conveyor_media::browser::{append_chrome_keychain_args, chrome_keychain_args};

// @verify=CHROME-MOCK.1
#[test]
fn macos_chrome_launch_includes_mock_keychain_flags() {
    let flags = chrome_keychain_args();
    let mut argv = vec!["--headless=new".to_string(), "--disable-gpu".to_string()];
    let before = argv.clone();
    append_chrome_keychain_args(&mut argv);

    if cfg!(target_os = "macos") {
        assert!(
            flags.iter().any(|flag| flag == "--use-mock-keychain"),
            "macOS keychain args must include --use-mock-keychain: {flags:?}"
        );
        assert!(
            flags.iter().any(|flag| flag == "--password-store=basic"),
            "macOS keychain args must include --password-store=basic: {flags:?}"
        );
        assert_eq!(&argv[..before.len()], before.as_slice());
        assert_eq!(&argv[before.len()..], flags.as_slice());

        // The flags must precede the positional page URL a launch appends.
        argv.push("https://example.test/".to_string());
        let url_index = argv.len() - 1;
        let mock_index = argv
            .iter()
            .position(|arg| arg == "--use-mock-keychain")
            .expect("--use-mock-keychain present");
        let password_store_index = argv
            .iter()
            .position(|arg| arg == "--password-store=basic")
            .expect("--password-store=basic present");
        assert!(mock_index < url_index);
        assert!(password_store_index < url_index);
    } else {
        assert!(
            flags.is_empty(),
            "non-macOS keychain args must be empty: {flags:?}"
        );
        assert_eq!(argv, before);
    }
}
