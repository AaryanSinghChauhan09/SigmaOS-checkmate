// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_validates_os_release_and_missing_paths() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-checkmate");
    let dir = std::env::temp_dir().join(format!(
        "sigmaos-checkmate-it-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let good = dir.join("os-release-good");
    let bad = dir.join("os-release-bad");
    std::fs::write(&good, "ID=sigmaos\nPRETTY_NAME=\"SigmaOS Trixie\"\n").unwrap();
    std::fs::write(&bad, "VERSION_ID=13\n").unwrap();

    // Act
    let ok_path = Command::new(bin)
        .args(["check-paths", good.to_str().unwrap()])
        .output()
        .expect("ok path");
    let miss_path = Command::new(bin)
        .args(["check-paths", "/nonexistent/sigmaos-xyz"])
        .output()
        .expect("miss path");
    let ok_os = Command::new(bin)
        .args(["os-release", good.to_str().unwrap()])
        .output()
        .expect("ok os");
    let bad_os = Command::new(bin)
        .args(["os-release", bad.to_str().unwrap()])
        .output()
        .expect("bad os");

    // Assert
    assert!(ok_path.status.success());
    assert!(!miss_path.status.success());
    assert!(ok_os.status.success());
    assert!(!bad_os.status.success());
    let _ = std::fs::remove_dir_all(&dir);
}
