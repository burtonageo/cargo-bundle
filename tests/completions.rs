use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    // Generating completions must work outside a Cargo project.
    let dir = tempfile::tempdir().unwrap();
    Command::new(env!("CARGO_BIN_EXE_cargo-bundle"))
        .args(args)
        .current_dir(dir.path())
        .env("CARGO", dir.path().join("missing-cargo"))
        .output()
        .unwrap()
}

#[test]
fn generates_scripts_from_the_bundle_options() {
    for shell in ["bash", "elvish", "fish", "nushell", "powershell", "zsh"] {
        let output = run(&["bundle", "--completions", shell]);
        assert!(
            output.status.success(),
            "{shell}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let script = String::from_utf8(output.stdout).unwrap();
        for expected in [
            "cargo-bundle",
            "binary-path",
            "format",
            "no-default-features",
        ] {
            assert!(script.contains(expected), "{shell} missing {expected}");
        }
    }
}

#[test]
fn direct_and_cargo_invocations_offer_the_same_nushell_values() {
    let direct = run(&["--completions", "nushell"]);
    let plugin = run(&["bundle", "--completions", "nushell"]);
    assert!(direct.status.success() && plugin.status.success());
    assert_eq!(direct.stdout, plugin.stdout);
    let script = String::from_utf8(direct.stdout).unwrap();
    assert!(script.contains("export extern cargo-bundle"));
    assert!(script.contains("appimage"));
    assert!(script.contains("nushell"));
}

#[test]
fn rejects_invalid_completions_before_bundling() {
    for args in [
        &["--completions"][..],
        &["--completions", "unknown"],
        &["--release", "--completions", "bash"],
        &["--completions", "zsh", "--format", "deb"],
    ] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("--completions"));
    }
}
