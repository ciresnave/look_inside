//! Builds a small crate that uses the derive and reads what the compiler prints.

use std::{fs, path::Path, process::Command};

#[test]
fn the_panic_message_holds_the_syntax_tree() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fixture");
    fs::create_dir_all(fixture.join("src")).unwrap();
    let manifest = format!(
        "[package]\nname = \"fixture\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
         [dependencies]\nlook_inside = {{ path = '{}' }}\n\n[workspace]\n",
        root.display()
    );
    fs::write(fixture.join("Cargo.toml"), manifest).unwrap();
    fs::copy(root.join("Cargo.lock"), fixture.join("Cargo.lock")).unwrap();
    fs::write(
        fixture.join("src/lib.rs"),
        "#[derive(look_inside::LookInside)]\nstruct MyStruct { one_field: u8 }\n",
    )
    .unwrap();

    let output = Command::new(env!("CARGO"))
        .args(["check", "--offline", "--color", "never"])
        .current_dir(&fixture)
        .env("CARGO_TARGET_DIR", fixture.join("target"))
        .output()
        .unwrap();
    let printed = String::from_utf8_lossy(&output.stderr);

    assert!(!output.status.success(), "{printed}");
    for expected in ["DeriveInput {", "\"MyStruct\"", "\"one_field\""] {
        assert!(printed.contains(expected), "missing {expected}:\n{printed}");
    }
}
