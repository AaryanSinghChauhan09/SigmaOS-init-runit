// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_renders_and_validates_runit_run_script() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-init-runit");
    let path = std::env::temp_dir().join(format!(
        "sigmaos-init-runit-it-{}-{}.sh",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));

    // Act
    let rendered = Command::new(bin)
        .args(["render-run", "/usr/bin/sigma-demo", "--foreground"])
        .output()
        .expect("render");
    assert!(rendered.status.success());
    std::fs::write(&path, &rendered.stdout).unwrap();
    let val = Command::new(bin)
        .args(["validate", path.to_str().unwrap()])
        .output()
        .expect("validate");
    let svc = Command::new(bin)
        .args(["service-dir", "sigma-demo"])
        .output()
        .expect("service-dir");
    let bad = Command::new(bin)
        .args(["render-run", "not-absolute"])
        .output()
        .expect("bad");

    // Assert
    let text = String::from_utf8_lossy(&rendered.stdout);
    assert!(text.contains("exec /usr/bin/sigma-demo --foreground"));
    assert!(val.status.success());
    assert_eq!(
        String::from_utf8_lossy(&svc.stdout).trim(),
        "/etc/sv/sigma-demo"
    );
    assert!(!bad.status.success());
    let _ = std::fs::remove_file(&path);
}
