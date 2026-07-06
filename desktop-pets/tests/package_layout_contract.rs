use std::path::{Path, PathBuf};

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repository root")
        .to_path_buf()
}

#[test]
fn all_four_portable_packages_have_executable_config_docs_and_rainbow_hope() {
    let output = repository_root().join("Executar fora do Códex");
    let packages = [
        ("Normal", "DesktopPets.exe"),
        ("Leves/Micro", "DesktopPetsMicro.exe"),
        ("Leves/Nano", "DesktopPetsNano.exe"),
        ("Leves/Pico", "DesktopPetsPico.exe"),
    ];

    for (relative, executable) in packages {
        let package = output.join(relative);
        for required in [
            executable,
            "config.json",
            "LEIA-ME.txt",
            "DIFERENCAS-ENTRE-EDICOES.txt",
            "pets/rainbow-hope/pet.json",
            "pets/rainbow-hope/spritesheet.webp",
        ] {
            assert!(
                package.join(required).is_file(),
                "missing {}",
                package.join(required).display()
            );
        }
    }

    assert!(output.join("LEIA-ME.txt").is_file());
    assert!(output.join("DIFERENCAS-ENTRE-EDICOES.txt").is_file());
    assert!(
        output
            .join("Normal")
            .join("AdicionarTodosOsPets.exe")
            .is_file(),
        "Normal must include the optional all-pets helper"
    );
    assert!(
        output
            .join("Leves")
            .join("Auxiliar opcional - Todos os Pets")
            .join("AdicionarTodosOsPets.exe")
            .is_file(),
        "light editions must have one separately downloadable helper"
    );
    assert!(
        output
            .join("Leves")
            .join("Auxiliar opcional - Todos os Pets")
            .join("LEIA-ME-AUXILIAR.txt")
            .is_file(),
        "optional helper folder must include its own instructions"
    );
    for relative in ["Leves/Micro", "Leves/Nano", "Leves/Pico"] {
        assert!(
            !output
                .join(relative)
                .join("AdicionarTodosOsPets.exe")
                .exists(),
            "light packages stay small by not bundling the helper directly: {relative}"
        );
    }
}

#[test]
fn portable_release_has_download_zips_and_checksums() {
    let root = repository_root();
    let expected = [
        "DesktopPets-Normal.zip",
        "DesktopPets-Micro.zip",
        "DesktopPets-Nano.zip",
        "DesktopPets-Pico.zip",
        "DesktopPets-Auxiliar-Todos-os-Pets.zip",
    ];

    let checksums =
        std::fs::read_to_string(root.join("CHECKSUMS-SHA256.txt")).expect("checksum manifest");
    let readme = std::fs::read_to_string(root.join("README.md")).expect("repository readme");

    for artifact in expected {
        let path = root.join(artifact);
        assert!(path.is_file(), "missing release ZIP {}", path.display());
        assert!(
            path.metadata().expect("zip metadata").len() > 1024,
            "release ZIP is unexpectedly small: {}",
            path.display()
        );
        assert!(
            checksums.contains(artifact),
            "checksum manifest does not mention {artifact}"
        );
        assert!(
            readme.contains(artifact),
            "README does not link directly to {artifact}"
        );
    }
}

#[test]
fn package_assets_include_icons_and_optional_signing_script() {
    let root = repository_root();
    let icons = root
        .join("desktop-pets")
        .join("package-assets")
        .join("icons");

    for icon in [
        "desktop-pets-normal.ico",
        "desktop-pets-micro.ico",
        "desktop-pets-nano.ico",
        "desktop-pets-pico.ico",
    ] {
        let path = icons.join(icon);
        assert!(path.is_file(), "missing icon {}", path.display());
        assert!(
            path.metadata().expect("icon metadata").len() > 100,
            "icon is unexpectedly small: {}",
            path.display()
        );
    }

    assert!(
        root.join("desktop-pets")
            .join("sign-portable.ps1")
            .is_file(),
        "missing optional signing script"
    );
}
