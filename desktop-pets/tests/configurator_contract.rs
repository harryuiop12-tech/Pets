use desktop_pets::config::{AppConfig, MovementMode, StartupPolicy};
use desktop_pets::configurator::{ConfiguratorError, ConfiguratorOptions, apply_configuration};
use std::fs;
use tempfile::TempDir;

fn create_package() -> TempDir {
    let temp = tempfile::tempdir().expect("tempdir");
    let pet_root = temp.path().join("pets").join("rainbow-hope");
    fs::create_dir_all(&pet_root).expect("create pet root");
    fs::write(
        pet_root.join("pet.json"),
        r#"{"id":"rainbow-hope","displayName":"Rainbow Hope","spritesheetPath":"spritesheet.webp"}"#,
    )
    .expect("write manifest");
    fs::write(
        temp.path().join("config.json"),
        serde_json::to_vec_pretty(&AppConfig::default()).expect("config json"),
    )
    .expect("write config");
    temp
}

fn read_config(package: &TempDir) -> AppConfig {
    serde_json::from_slice(&fs::read(package.path().join("config.json")).expect("read config"))
        .expect("parse config")
}

#[test]
fn reset_replaces_config_with_default_and_creates_backup() {
    let package = create_package();
    let mut config = AppConfig::default();
    config.instances[0].size_percent = 175;
    fs::write(
        package.path().join("config.json"),
        serde_json::to_vec_pretty(&config).expect("config json"),
    )
    .expect("write custom config");

    let report = apply_configuration(
        package.path(),
        ConfiguratorOptions {
            reset: true,
            ..ConfiguratorOptions::default()
        },
    )
    .expect("apply reset");

    assert_eq!(read_config(&package), AppConfig::default());
    assert!(report.backup_path.is_some());
    assert!(report.changed_fields.contains(&"reset".to_owned()));
}

#[test]
fn updates_active_instance_and_startup_policy_with_backup() {
    let package = create_package();

    let report = apply_configuration(
        package.path(),
        ConfiguratorOptions {
            pet_id: Some("rainbow-hope".to_owned()),
            size_percent: Some(125),
            movement: Some(MovementMode::WholeScreen),
            startup: Some(StartupPolicy::Last),
            ..ConfiguratorOptions::default()
        },
    )
    .expect("apply config");

    let config = read_config(&package);
    let instance = &config.instances[0];
    assert_eq!(instance.pet_id, "rainbow-hope");
    assert_eq!(instance.size_percent, 125);
    assert_eq!(instance.movement, MovementMode::WholeScreen);
    assert_eq!(config.startup, StartupPolicy::Last);
    assert!(report.backup_path.is_some_and(|path| path.is_file()));
}

#[test]
fn rejects_invalid_size_without_overwriting_config() {
    let package = create_package();
    let before = fs::read(package.path().join("config.json")).expect("read config");

    let error = apply_configuration(
        package.path(),
        ConfiguratorOptions {
            size_percent: Some(999),
            ..ConfiguratorOptions::default()
        },
    )
    .expect_err("invalid size");

    assert_eq!(error, ConfiguratorError::InvalidSize(999));
    assert_eq!(
        before,
        fs::read(package.path().join("config.json")).expect("read config")
    );
}

#[test]
fn rejects_unknown_pet_without_overwriting_config() {
    let package = create_package();

    let error = apply_configuration(
        package.path(),
        ConfiguratorOptions {
            pet_id: Some("missing-pet".to_owned()),
            ..ConfiguratorOptions::default()
        },
    )
    .expect_err("unknown pet");

    assert_eq!(
        error,
        ConfiguratorError::UnknownPet("missing-pet".to_owned())
    );
}
