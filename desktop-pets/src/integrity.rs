use crate::config::{AppConfig, CONFIG_SCHEMA_VERSION};
use crate::edition::Edition;
use crate::pet::{Atlas, PetManifest};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegrityIssue {
    pub severity: Severity,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegrityReport {
    pub root: PathBuf,
    pub checked_pets: usize,
    pub issues: Vec<IntegrityIssue>,
}

impl IntegrityReport {
    pub fn is_ok(&self) -> bool {
        !self
            .issues
            .iter()
            .any(|issue| issue.severity == Severity::Error)
    }

    fn error(&mut self, message: impl Into<String>) {
        self.issues.push(IntegrityIssue {
            severity: Severity::Error,
            message: message.into(),
        });
    }

    fn warning(&mut self, message: impl Into<String>) {
        self.issues.push(IntegrityIssue {
            severity: Severity::Warning,
            message: message.into(),
        });
    }
}

pub fn check_installation(root: &Path) -> IntegrityReport {
    let mut report = IntegrityReport {
        root: root.to_path_buf(),
        checked_pets: 0,
        issues: Vec::new(),
    };

    if !root.is_dir() {
        report.error(format!(
            "A pasta de instalação não existe: {}",
            root.display()
        ));
        return report;
    }

    check_executable(root, &mut report);
    check_config(root, &mut report);
    check_pets(root, &mut report);
    report
}

pub fn format_integrity_report(report: &IntegrityReport) -> String {
    let status = if report.is_ok() {
        "OK"
    } else {
        "COM PROBLEMAS"
    };
    format!(
        "Verificação de integridade dos Desktop Pets\n\n\
         Pasta:\n{}\n\n\
         Status: {status}\n\
         Pets verificados: {}\n\n\
         Problemas:\n{}",
        report.root.display(),
        report.checked_pets,
        format_issues(&report.issues)
    )
}

fn check_executable(root: &Path, report: &mut IntegrityReport) {
    let has_known_executable = edition_executables()
        .iter()
        .any(|name| root.join(name).is_file());
    if !has_known_executable {
        report.error("Nenhum executável principal foi encontrado na pasta.");
    }
}

fn check_config(root: &Path, report: &mut IntegrityReport) {
    let path = root.join("config.json");
    let Ok(bytes) = fs::read(&path) else {
        report.error(format!(
            "config.json ausente ou ilegível: {}",
            path.display()
        ));
        return;
    };
    match serde_json::from_slice::<AppConfig>(&bytes) {
        Ok(config) if config.schema_version == CONFIG_SCHEMA_VERSION => {}
        Ok(config) => report.error(format!(
            "config.json usa schema não suportado: {}",
            config.schema_version
        )),
        Err(error) => report.error(format!("config.json inválido: {error}")),
    }
}

fn check_pets(root: &Path, report: &mut IntegrityReport) {
    let pets_root = root.join("pets");
    if !pets_root.is_dir() {
        report.error(format!("Pasta de pets ausente: {}", pets_root.display()));
        return;
    }

    let default_manifest = pets_root.join("rainbow-hope").join("pet.json");
    if !default_manifest.is_file() {
        report.error(format!(
            "Pet padrão Rainbow Hope ausente: {}",
            default_manifest.display()
        ));
    }

    let Ok(entries) = fs::read_dir(&pets_root) else {
        report.error(format!(
            "Não foi possível ler a pasta: {}",
            pets_root.display()
        ));
        return;
    };

    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            report.warning(format!(
                "Não foi possível identificar: {}",
                entry.path().display()
            ));
            continue;
        };
        if !file_type.is_dir() || entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        report.checked_pets += 1;
        check_pet_directory(&entry.path(), report);
    }

    if report.checked_pets == 0 {
        report.error("Nenhum pet válido foi encontrado para verificação.");
    }
}

fn check_pet_directory(pet_root: &Path, report: &mut IntegrityReport) {
    let manifest_path = pet_root.join("pet.json");
    let manifest = match PetManifest::load(&manifest_path) {
        Ok(manifest) => manifest,
        Err(error) => {
            report.error(format!(
                "Manifest inválido em {}: {error}",
                manifest_path.display()
            ));
            return;
        }
    };

    if pet_root
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name != manifest.id)
    {
        report.warning(format!(
            "A pasta {} não bate com o id do pet {}.",
            pet_root.display(),
            manifest.id
        ));
    }

    let spritesheet = pet_root.join(&manifest.spritesheet_path);
    if !spritesheet.is_file() {
        report.error(format!("Spritesheet ausente: {}", spritesheet.display()));
        return;
    }
    if let Err(error) = Atlas::load(&spritesheet) {
        report.error(format!(
            "Spritesheet inválido em {}: {error}",
            spritesheet.display()
        ));
    }
}

fn edition_executables() -> [&'static str; 4] {
    [
        Edition::Normal.profile().executable_name,
        Edition::Micro.profile().executable_name,
        Edition::Nano.profile().executable_name,
        Edition::Pico.profile().executable_name,
    ]
}

fn format_issues(issues: &[IntegrityIssue]) -> String {
    if issues.is_empty() {
        "  (nenhum)".to_owned()
    } else {
        issues
            .iter()
            .map(|issue| {
                let severity = match issue.severity {
                    Severity::Error => "ERRO",
                    Severity::Warning => "AVISO",
                };
                format!("  - [{severity}] {}", issue.message)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
