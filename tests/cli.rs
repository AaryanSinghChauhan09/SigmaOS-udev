use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_file(name: &str, content: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("sigmaos_udev_{name}_{nanos}"));
    fs::write(&path, content).expect("write temp file");
    path
}

#[test]
fn cli_eval_json_outputs_symlinks_and_name() {
    // Arrange
    let event_file = temp_file(
        "ev",
        "ACTION=add\nDEVPATH=/devices/pci/sda1\nSUBSYSTEM=block\nDEVNAME=sda1\nID_SERIAL=DISK_123\n",
    );
    let rules_file = temp_file(
        "rules",
        "ACTION==\"add\", SUBSYSTEM==\"block\", SYMLINK+=\"disk/by-id/$env{ID_SERIAL}\"\n",
    );
    let bin = env!("CARGO_BIN_EXE_sigmaos-udev");

    // Act
    let out = Command::new(bin)
        .args(["eval", "--rules"])
        .arg(&rules_file)
        .arg("--json")
        .arg(&event_file)
        .output()
        .expect("run cli");

    let _ = fs::remove_file(&event_file);
    let _ = fs::remove_file(&rules_file);

    // Assert
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"name\":\"sda1\""));
    assert!(stdout.contains("disk/by-id/DISK_123"));
}

#[test]
fn cli_rejects_unknown_subcommand_and_invalid_rules() {
    // Arrange
    let bad_rules = temp_file("bad_rules", "ACTION==unquoted\n");
    let bin = env!("CARGO_BIN_EXE_sigmaos-udev");

    // Act
    let bad_cmd = Command::new(bin).arg("nope").output().expect("run cli");
    let bad_parse = Command::new(bin)
        .args(["check-rules"])
        .arg(&bad_rules)
        .output()
        .expect("run cli");
    let _ = fs::remove_file(&bad_rules);

    // Assert
    assert!(!bad_cmd.status.success());
    assert!(!bad_parse.status.success());
}
