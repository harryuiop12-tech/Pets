use crate::config::{
    AppConfig, ConfigError, MovementMode, SavedInstance, StartupPolicy, validate_size,
};
use crate::pet::PetManifest;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ConfiguratorOptions {
    pub reset: bool,
    pub pet_id: Option<String>,
    pub size_percent: Option<u16>,
    pub movement: Option<MovementMode>,
    pub startup: Option<StartupPolicy>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfiguratorReport {
    pub root: PathBuf,
    pub config_path: PathBuf,
    pub backup_path: Option<PathBuf>,
    pub changed_fields: Vec<String>,
    pub config: AppConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ConfiguratorError {
    #[error("pet desconhecido: {0}")]
    UnknownPet(String),
    #[error("tamanho inválido: {0}")]
    InvalidSize(u16),
    #[error("erro de configuração: {0}")]
    Config(String),
    #[error("erro de I/O: {0}")]
    Io(String),
    #[error("JSON inválido: {0}")]
    Json(String),
}

pub fn apply_configuration(
    root: &Path,
    options: ConfiguratorOptions,
) -> Result<ConfiguratorReport, ConfiguratorError> {
    if let Some(size_percent) = options.size_percent {
        validate_size(size_percent).map_err(|_| ConfiguratorError::InvalidSize(size_percent))?;
    }
    if let Some(pet_id) = &options.pet_id {
        validate_pet(root, pet_id)?;
    }

    let config_path = root.join("config.json");
    let original_config = if options.reset || !config_path.is_file() {
        None
    } else {
        Some(load_config(&config_path)?)
    };
    let mut config = if options.reset {
        AppConfig::default()
    } else {
        original_config.clone().unwrap_or_default()
    };
    ensure_instance(&mut config);

    let mut changed_fields = Vec::new();
    if options.reset {
        changed_fields.push("reset".to_owned());
    }

    let active_index = active_instance_index(&config);
    if let Some(pet_id) = options.pet_id {
        if config.instances[active_index].pet_id != pet_id {
            config.instances[active_index].pet_id = pet_id;
            changed_fields.push("pet".to_owned());
        }
    }
    if let Some(size_percent) = options.size_percent {
        if config.instances[active_index].size_percent != size_percent {
            config.instances[active_index].size_percent = size_percent;
            changed_fields.push("size".to_owned());
        }
    }
    if let Some(movement) = options.movement {
        if config.instances[active_index].movement != movement {
            config.instances[active_index].movement = movement;
            changed_fields.push("movement".to_owned());
        }
    }
    if let Some(startup) = options.startup {
        if config.startup != startup {
            config.startup = startup;
            changed_fields.push("startup".to_owned());
        }
    }

    let backup_path = if config_path.is_file() && !changed_fields.is_empty() {
        Some(create_backup(&config_path)?)
    } else {
        None
    };
    crate::config::save_atomic(&config_path, &config)
        .map_err(|error| ConfiguratorError::Config(error.to_string()))?;

    Ok(ConfiguratorReport {
        root: root.to_path_buf(),
        config_path,
        backup_path,
        changed_fields,
        config,
    })
}

pub fn format_configurator_report(report: &ConfiguratorReport) -> String {
    format!(
        "Configuração dos Desktop Pets\n\n\
         Pasta:\n{}\n\n\
         Arquivo:\n{}\n\n\
         Backup:\n{}\n\n\
         Alterações:\n{}",
        report.root.display(),
        report.config_path.display(),
        report
            .backup_path
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "(nenhum)".to_owned()),
        format_changed_fields(&report.changed_fields)
    )
}

fn validate_pet(root: &Path, pet_id: &str) -> Result<(), ConfiguratorError> {
    let manifest_path = root.join("pets").join(pet_id).join("pet.json");
    let manifest = PetManifest::load(&manifest_path)
        .map_err(|_| ConfiguratorError::UnknownPet(pet_id.to_owned()))?;
    if manifest.id == pet_id {
        Ok(())
    } else {
        Err(ConfiguratorError::UnknownPet(pet_id.to_owned()))
    }
}

fn load_config(path: &Path) -> Result<AppConfig, ConfiguratorError> {
    let bytes = fs::read(path).map_err(|error| ConfiguratorError::Io(error.to_string()))?;
    serde_json::from_slice::<AppConfig>(&bytes)
        .map_err(|error| ConfiguratorError::Json(error.to_string()))
}

fn ensure_instance(config: &mut AppConfig) {
    if config.instances.is_empty() {
        let instance = SavedInstance::default();
        config.last_active = Some(instance.id);
        config.instances.push(instance);
    }
}

fn active_instance_index(config: &AppConfig) -> usize {
    config
        .last_active
        .and_then(|id| {
            config
                .instances
                .iter()
                .position(|instance| instance.id == id)
        })
        .unwrap_or(0)
}

fn create_backup(path: &Path) -> Result<PathBuf, ConfiguratorError> {
    let backup = backup_path(path);
    fs::copy(path, &backup).map_err(|error| ConfiguratorError::Io(error.to_string()))?;
    Ok(backup)
}

fn backup_path(path: &Path) -> PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis());
    let mut candidate = path.with_file_name(format!("config.backup-{timestamp}.json"));
    let mut suffix = 1_u32;
    while candidate.exists() {
        candidate = path.with_file_name(format!("config.backup-{timestamp}-{suffix}.json"));
        suffix = suffix.saturating_add(1);
    }
    candidate
}

fn format_changed_fields(fields: &[String]) -> String {
    if fields.is_empty() {
        "  (nenhuma)".to_owned()
    } else {
        fields
            .iter()
            .map(|field| format!("  - {field}"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl From<ConfigError> for ConfiguratorError {
    fn from(value: ConfigError) -> Self {
        Self::Config(value.to_string())
    }
}
