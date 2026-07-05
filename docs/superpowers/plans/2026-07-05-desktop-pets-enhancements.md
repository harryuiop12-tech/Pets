# Desktop Pets Enhancements Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement the approved Desktop Pets enhancement set: ZIP downloads, richer helper reports, integrity/configuration auxiliaries, about/help, behavior states, icons/signing preparation, docs, checksums, validation, and push to `main`.

**Architecture:** Keep the app native and portable. Add small Rust modules for reusable helper logic (`portable`, `integrity`, `configurator`) and thin Windows binaries for user-facing auxiliaries. Extend `build-portable.ps1` as the single artifact generator for folders, ZIPs, checksums, and optional signing/documentation assets.

**Tech Stack:** Rust 2024, Win32 via `windows-sys`, PowerShell packaging, Cargo integration tests.

---

## File map

- Modify `desktop-pets/build-portable.ps1`: generate ZIPs, checksums, optional helper folders, and copy new binaries/docs/icons.
- Modify `README.md`, `CHECKSUMS-SHA256.txt`, `desktop-pets/package-assets/*.txt`, generated docs under `Executar fora do Códex/`.
- Modify `desktop-pets/src/all_pets_helper.rs` and `desktop-pets/src/bin/add_all_pets.rs`: detailed report and silent mode.
- Create `desktop-pets/src/portable.rs`: shared edition-folder detection, report writing, CLI helpers, message formatting.
- Create `desktop-pets/src/integrity.rs` and `desktop-pets/src/bin/verify_integrity.rs`: integrity checker.
- Create `desktop-pets/src/configurator.rs` and `desktop-pets/src/bin/configure_pets.rs`: config editor with backups.
- Modify `desktop-pets/src/behavior/mood.rs`: new logical moods using existing atlas states.
- Modify `desktop-pets/src/windows/app.rs` and `desktop-pets/src/windows/mod.rs`: menu `Sobre / Ajuda` and pure about text.
- Modify `desktop-pets/Cargo.toml`, `desktop-pets/src/lib.rs`.
- Create/update tests:
  - `desktop-pets/tests/package_layout_contract.rs`
  - `desktop-pets/tests/package_docs_contract.rs`
  - `desktop-pets/tests/all_pets_helper_contract.rs`
  - `desktop-pets/tests/integrity_contract.rs`
  - `desktop-pets/tests/configurator_contract.rs`
  - `desktop-pets/tests/mood_contract.rs`
  - `desktop-pets/tests/windows_contract.rs`

---

### Task 1: Package ZIPs, checksums, and download docs

- [ ] Write failing package layout/docs tests requiring five ZIPs, root README direct links, and `CHECKSUMS-SHA256.txt` entries.
- [ ] Run the focused package tests and confirm they fail because ZIP artifacts are absent.
- [ ] Extend `build-portable.ps1` to generate:
  - `DesktopPets-Normal.zip`
  - `DesktopPets-Micro.zip`
  - `DesktopPets-Nano.zip`
  - `DesktopPets-Pico.zip`
  - `DesktopPets-Auxiliar-Todos-os-Pets.zip`
  - updated `CHECKSUMS-SHA256.txt`
- [ ] Update `README.md` with direct links and extraction instructions.
- [ ] Run `desktop-pets\build-portable.ps1 -SkipChecks`, then focused package tests.
- [ ] Commit as `Generate portable Desktop Pets ZIP downloads`.

### Task 2: Detailed and silent `AdicionarTodosOsPets.exe`

- [ ] Extend helper tests to require per-item lists in `InstallReport` and formatted report text.
- [ ] Add tests for silent-mode flag parsing and report file path.
- [ ] Run focused helper tests and confirm failures.
- [ ] Modify `InstallReport` to include `added_embedded_ids`, `added_codex_ids`, `existing_ids`, and `invalid_sources`.
- [ ] Modify the binary to accept `--silent`, respect `DESKTOP_PETS_HELPER_SILENT=1`, write `relatorio-adicionar-todos-os-pets.txt` in silent mode, and suppress MessageBox.
- [ ] Run helper tests and commit as `Improve all-pets helper reporting`.

### Task 3: Integrity checker auxiliary

- [ ] Add `integrity_contract.rs` tests for valid package, missing `config.json`, invalid pet manifest, and summary/report text.
- [ ] Run tests and confirm module/binary are missing.
- [ ] Implement `integrity.rs` with `check_installation(root) -> IntegrityReport`.
- [ ] Add binary `VerificarIntegridadePets.exe` with normal MessageBox and `--silent` stdout/report behavior.
- [ ] Add binary to `Cargo.toml` and package script.
- [ ] Run integrity tests and commit as `Add portable integrity checker`.

### Task 4: Configurator auxiliary

- [ ] Add `configurator_contract.rs` tests for reset, pet selection, size/movement/startup updates, invalid values, and backup creation.
- [ ] Run tests and confirm module/binary are missing.
- [ ] Implement `configurator.rs` with safe same-folder config editing and backup.
- [ ] Add binary `ConfigurarDesktopPets.exe`, CLI arguments, double-click help MessageBox, and packaging into Normal/optional auxiliaries.
- [ ] Run configurator tests and commit as `Add portable Desktop Pets configurator`.

### Task 5: About/help menu and integrity entry point

- [ ] Add Windows contract tests for about text containing edition, root, pet count, pet ID, size, movement, and portability warning.
- [ ] Run tests and confirm about helper does not exist.
- [ ] Add menu command `Sobre / Ajuda`, pure `about_text`, and MessageBox handler.
- [ ] Optionally add `Verificar integridade` menu item that launches the checker when present in the same folder; otherwise show a short message.
- [ ] Run windows tests and commit as `Add Desktop Pets about and help menu`.

### Task 6: Extra behavior states

- [ ] Add mood tests for `IdleResting`, `Startled`, `Celebrating`, `Curious`, and `Tired`.
- [ ] Run tests and confirm failures.
- [ ] Extend `Mood` and `MoodEngine` while mapping to existing animations:
  - resting -> `Waiting`
  - startled -> `Jumping`
  - celebrating -> `Waving`
  - curious -> `Review`
  - tired -> `Failed`
- [ ] Preserve existing overload behavior and thresholds.
- [ ] Run mood tests and commit as `Add richer Desktop Pets mood states`.

### Task 7: Icons and signing preparation

- [ ] Add package tests requiring icon files and signing script.
- [ ] Generate or add small `.ico` files under `desktop-pets/package-assets/icons/`.
- [ ] Add optional `desktop-pets/sign-portable.ps1` that signs only when a certificate thumbprint/path is provided and fails clearly otherwise.
- [ ] Update docs explaining unsigned default and SmartScreen.
- [ ] Commit as `Prepare icons and optional signing workflow`.

### Task 8: Final packaging, smoke, and publish

- [ ] Run `desktop-pets\build-portable.ps1`.
- [ ] Run smoke for:
  - all four main executables open a window;
  - `AdicionarTodosOsPets.exe --silent` imports embedded and synthetic Codex pet;
  - `VerificarIntegridadePets.exe --silent` succeeds on a valid temporary package;
  - `ConfigurarDesktopPets.exe --silent --size 125 --pet rainbow-hope` edits a temporary config and creates backup.
- [ ] Update `edition-measurements.json` if package sizes changed.
- [ ] Check `git status` and ensure no unrelated files are staged.
- [ ] Fetch `origin/main`, rebase if remote advanced, rerun final verification if rebase changes artifacts, push to `main`.

