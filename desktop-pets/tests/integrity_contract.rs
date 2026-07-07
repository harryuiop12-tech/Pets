use desktop_pets::config::AppConfig;
use desktop_pets::integrity::{Severity, check_installation, format_integrity_report};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("desktop-pets has repository parent")
        .to_path_buf()
}

fn create_valid_package() -> TempDir {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();
    let pet_root = root.join("pets").join("rainbow-hope");
    fs::create_dir_all(&pet_root).expect("create pet root");
    fs::write(
        root.join("config.json"),
        serde_json::to_vec_pretty(&AppConfig::default()).expect("config json"),
    )
    .expect("write config");
    fs::write(root.join("DesktopPets.exe"), []).expect("write executable placeholder");
    fs::copy(
        repo_root()
            .join("pets")
            .join("rainbow-hope")
            .join("pet.json"),
        pet_root.join("pet.json"),
    )
    .expect("copy manifest");
    fs::copy(
        repo_root()
            .join("pets")
            .join("rainbow-hope")
            .join("spritesheet.webp"),
        pet_root.join("spritesheet.webp"),
    )
    .expect("copy spritesheet");
    temp
}

#[test]
fn valid_package_has_no_integrity_errors() {
    let package = create_valid_package();

    let report = check_installation(package.path());

    assert!(report.is_ok(), "{report:#?}");
    assert_eq!(report.checked_pets, 1);
}

#[test]
fn missing_config_json_is_reported_as_error() {
    let package = create_valid_package();
    fs::remove_file(package.path().join("config.json")).expect("remove config");

    let report = check_installation(package.path());

    assert!(!report.is_ok());
    assert!(report.issues.iter().any(|issue| {
        issue.severity == Severity::Error && issue.message.contains("config.json")
    }));
}

#[test]
fn invalid_pet_manifest_is_reported_as_error() {
    let package = create_valid_package();
    fs::write(
        package
            .path()
            .join("pets")
            .join("rainbow-hope")
            .join("pet.json"),
        r#"{"id":"INVALID","displayName":"","spritesheetPath":"../bad.webp"}"#,
    )
    .expect("write invalid manifest");

    let report = check_installation(package.path());

    assert!(!report.is_ok());
    assert!(report.issues.iter().any(|issue| {
        issue.severity == Severity::Error && issue.message.contains("rainbow-hope")
    }));
}

#[test]
fn formatted_integrity_report_summarizes_status_root_and_issues() {
    let package = create_valid_package();
    let report = check_installation(package.path());

    let text = format_integrity_report(&report);

    assert!(text.contains("Verificação de integridade"));
    assert!(text.contains("Status: OK"));
    assert!(text.contains("Pets verificados: 1"));
    assert!(text.contains(&package.path().display().to_string()));
}

#[test]
fn silent_binary_writes_integrity_report_even_when_package_is_valid() {
    let package = create_valid_package();
    let binary = package.path().join("VerificarIntegridadePets.exe");
    fs::copy(env!("CARGO_BIN_EXE_VerificarIntegridadePets"), &binary)
        .expect("copy integrity checker binary");

    let output = Command::new(&binary)
        .arg("--silent")
        .output()
        .expect("run integrity checker");

    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let report_path = package.path().join("relatorio-integridade-pets.txt");
    let text = fs::read_to_string(report_path).expect("integrity report text");
    assert!(text.contains("Status: OK"));
    assert!(text.contains("Pets verificados: 1"));
}
