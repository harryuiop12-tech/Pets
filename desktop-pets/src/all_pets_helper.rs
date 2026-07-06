use crate::library::{LibraryError, PetLibrary, ReplacePolicy};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use thiserror::Error;
use uuid::Uuid;

pub const EDITION_EXECUTABLES: &[&str] = &[
    "DesktopPets.exe",
    "DesktopPetsMicro.exe",
    "DesktopPetsNano.exe",
    "DesktopPetsPico.exe",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallTarget {
    pub root: PathBuf,
    pub pets_dir: PathBuf,
}

#[derive(Debug, Error)]
pub enum HelperError {
    #[error("coloque AdicionarTodosOsPets.exe na mesma pasta de uma edição Desktop Pets: {0}")]
    MissingEditionExecutable(PathBuf),
    #[error("config.json ausente na pasta da edição: {0}")]
    MissingConfig(PathBuf),
    #[error("erro de arquivo: {0}")]
    Io(#[from] io::Error),
    #[error(transparent)]
    Library(#[from] LibraryError),
}

pub fn detect_install_target(exe_dir: &Path) -> Result<InstallTarget, HelperError> {
    let has_edition = EDITION_EXECUTABLES
        .iter()
        .any(|name| exe_dir.join(name).is_file());
    if !has_edition {
        return Err(HelperError::MissingEditionExecutable(exe_dir.to_path_buf()));
    }
    if !exe_dir.join("config.json").is_file() {
        return Err(HelperError::MissingConfig(exe_dir.to_path_buf()));
    }

    let pets_dir = exe_dir.join("pets");
    fs::create_dir_all(&pets_dir)?;
    Ok(InstallTarget {
        root: exe_dir.to_path_buf(),
        pets_dir,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmbeddedPetSource {
    pub id: &'static str,
    pub manifest_name: &'static str,
    pub manifest: &'static [u8],
    pub spritesheet_name: &'static str,
    pub spritesheet: &'static [u8],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodexPetSource {
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodexPetSources {
    pub sources: Vec<CodexPetSource>,
    pub absent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallReport {
    pub added_embedded: usize,
    pub added_codex: usize,
    pub skipped_existing: usize,
    pub skipped_invalid: usize,
    pub codex_absent: bool,
    pub destination: PathBuf,
    pub added_embedded_ids: Vec<String>,
    pub added_codex_ids: Vec<String>,
    pub existing_ids: Vec<String>,
    pub invalid_sources: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ImportOutcome {
    Added(String),
    Existing(String),
    Invalid(String),
}

pub fn scan_codex_pet_sources(root: &Path) -> Result<CodexPetSources, HelperError> {
    if !root.exists() {
        return Ok(CodexPetSources {
            sources: Vec::new(),
            absent: true,
        });
    }

    let mut sources = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_symlink() || !file_type.is_dir() {
            continue;
        }
        let path = entry.path();
        if path.join("pet.json").is_file() {
            sources.push(CodexPetSource { path });
        }
    }
    sources.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(CodexPetSources {
        sources,
        absent: false,
    })
}

pub fn install_all_pets(
    target: &InstallTarget,
    embedded: &[EmbeddedPetSource],
    codex: &CodexPetSources,
) -> Result<InstallReport, HelperError> {
    let library = PetLibrary::open(&target.pets_dir)?;
    let mut report = InstallReport {
        added_embedded: 0,
        added_codex: 0,
        skipped_existing: 0,
        skipped_invalid: 0,
        codex_absent: codex.absent,
        destination: target.pets_dir.clone(),
        added_embedded_ids: Vec::new(),
        added_codex_ids: Vec::new(),
        existing_ids: Vec::new(),
        invalid_sources: Vec::new(),
    };

    for pet in embedded {
        match import_embedded_pet(&library, target, pet)? {
            ImportOutcome::Added(id) => {
                report.added_embedded += 1;
                report.added_embedded_ids.push(id);
            }
            ImportOutcome::Existing(id) => {
                report.skipped_existing += 1;
                report.existing_ids.push(id);
            }
            ImportOutcome::Invalid(source) => {
                report.skipped_invalid += 1;
                report.invalid_sources.push(source);
            }
        }
    }

    for source in &codex.sources {
        match import_directory_source(&library, &source.path) {
            ImportOutcome::Added(id) => {
                report.added_codex += 1;
                report.added_codex_ids.push(id);
            }
            ImportOutcome::Existing(id) => {
                report.skipped_existing += 1;
                report.existing_ids.push(id);
            }
            ImportOutcome::Invalid(source) => {
                report.skipped_invalid += 1;
                report.invalid_sources.push(source);
            }
        }
    }

    Ok(report)
}

fn import_embedded_pet(
    library: &PetLibrary,
    target: &InstallTarget,
    pet: &EmbeddedPetSource,
) -> Result<ImportOutcome, HelperError> {
    let staging = target.pets_dir.join(format!(".helper-{}", Uuid::new_v4()));
    let package = staging.join("package");
    let result =
        write_embedded_package(&package, pet).map(|()| import_directory_source(library, &package));

    if staging.exists() {
        let _ = fs::remove_dir_all(&staging);
    }

    result
}

fn write_embedded_package(package: &Path, pet: &EmbeddedPetSource) -> Result<(), HelperError> {
    if pet.manifest_name != "pet.json" || !is_simple_file_name(pet.spritesheet_name) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("embedded pet has unsafe file names: {}", pet.id),
        )
        .into());
    }
    fs::create_dir_all(package)?;
    fs::write(package.join(pet.manifest_name), pet.manifest)?;
    fs::write(package.join(pet.spritesheet_name), pet.spritesheet)?;
    Ok(())
}

fn import_directory_source(library: &PetLibrary, source: &Path) -> ImportOutcome {
    match library.import(source, ReplacePolicy::Reject) {
        Ok(manifest) => ImportOutcome::Added(manifest.id),
        Err(LibraryError::AlreadyExists(id)) => ImportOutcome::Existing(id),
        Err(_) => ImportOutcome::Invalid(source.display().to_string()),
    }
}

fn is_simple_file_name(name: &str) -> bool {
    Path::new(name)
        .file_name()
        .and_then(|file_name| file_name.to_str())
        .is_some_and(|file_name| file_name == name)
}

pub fn format_install_report(report: &InstallReport) -> String {
    let codex_status = if report.codex_absent {
        "A pasta .codex\\pets não foi encontrada."
    } else {
        "A pasta .codex\\pets foi verificada sem ser modificada."
    };
    format!(
        "Pets adicionados do catálogo embutido: {}\n{}\n\n\
         Pets adicionados do Codex: {}\n{}\n\n\
         Pets já existentes ignorados: {}\n{}\n\n\
         Pets inválidos ignorados: {}\n{}\n\n\
         {}\n\n\
         Destino:\n{}",
        report.added_embedded,
        bullet_list(&report.added_embedded_ids),
        report.added_codex,
        bullet_list(&report.added_codex_ids),
        report.skipped_existing,
        bullet_list(&report.existing_ids),
        report.skipped_invalid,
        bullet_list(&report.invalid_sources),
        codex_status,
        report.destination.display()
    )
}

fn bullet_list(items: &[String]) -> String {
    if items.is_empty() {
        "  (nenhum)".to_owned()
    } else {
        items
            .iter()
            .map(|item| format!("  - {item}"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
