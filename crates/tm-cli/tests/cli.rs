use std::path::PathBuf;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_tm-app"))
}

/// Fixture root inside the workspace: the agent sandbox denies writes to %TEMP%.
fn fixture_root(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-tmp")
        .join(format!("cli-{name}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn version_json_is_pure_json_on_stdout() {
    let out = bin().args(["version", "--json"]).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let value: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("stdout must be only JSON");
    assert_eq!(value["name"], "tm-app");
    assert_eq!(value["schemaVersion"], 3);
}

#[test]
fn doctor_exits_zero_and_reports_six_checks() {
    let root = fixture_root("healthy");
    let out = bin()
        .args(["doctor", "--json"])
        .env("TM_APP_MANAGER_ROOT", &root)
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["checks"].as_array().unwrap().len(), 6);
    assert_eq!(value["platform"], std::env::consts::OS);
}

#[test]
fn doctor_fails_on_settings_outside_the_allowed_bounds() {
    let root = fixture_root("out-of-bounds");
    let config = root.join("config");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(
        config.join("settings.json"),
        r#"{
            "schemaVersion": 3,
            "paths": {
                "productionRoot": "Apps", "dataRoot": "Data", "configRoot": "Config",
                "logsRoot": "Logs", "cacheRoot": "Cache", "backupsRoot": "Backups"
            },
            "runtime": { "processScanIntervalSecs": 1, "maxConcurrentBuilds": 0 },
            "ports": { "dev": { "start": 80, "end": 90 } }
        }"#,
    )
    .unwrap();

    let out = bin()
        .args(["doctor"])
        .env("TM_APP_MANAGER_ROOT", &root)
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(6), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("processScanIntervalSecs"), "{stdout}");
    assert!(stdout.contains("ports.dev"), "{stdout}");
}

#[test]
fn doctor_exits_six_when_settings_are_corrupt() {
    let root = fixture_root("corrupt");
    let config = root.join("config");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(config.join("settings.json"), "not json").unwrap();

    let out = bin()
        .args(["doctor"])
        .env("TM_APP_MANAGER_ROOT", &root)
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(6), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("unhealthy"), "{stdout}");
}

#[test]
fn unknown_command_exits_two() {
    assert_eq!(bin().arg("nope").output().unwrap().status.code(), Some(2));
}
