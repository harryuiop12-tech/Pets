from __future__ import annotations

import json
import sys
from pathlib import Path


REPO_ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO_ROOT))

from installer.pet_installer.checksums import collect_sha256, render_sha256_file


def _load_manifest() -> dict[str, object]:
    return json.loads((REPO_ROOT / "pets" / "manifest.json").read_text(encoding="utf-8"))


def _catalog_table(pets: list[dict[str, object]]) -> list[str]:
    lines = [
        "| Pet | Preview | Download | Arquivos |",
        "| --- | --- | --- | --- |",
    ]
    for pet in pets:
        display = str(pet["displayName"])
        preview = str(pet["preview"])
        download = str(pet["download"])
        download_name = Path(download).name
        pet_json = str(pet["petJson"])
        folder = str(Path(pet_json).parent).replace("\\", "/")
        lines.append(
            f"| {display} | ![{display}]({preview}) | "
            f"[{download_name}]({download}) | [pasta]({folder}/) |"
        )
    return lines


def write_catalog() -> None:
    manifest = _load_manifest()
    pets = list(manifest["pets"])
    standard = [pet for pet in pets if "/fusões/" not in str(pet["petJson"])]
    fusions = [pet for pet in pets if "/fusões/" in str(pet["petJson"])]
    lines = [
        "# Catálogo de pets",
        "",
        "Todos os pets publicados neste repositório, com preview e download individual.",
        "",
        "## Pets",
        "",
        *_catalog_table(standard),
        "",
        "## Fusões",
        "",
        *_catalog_table(fusions),
        "",
        "## Instalador",
        "",
        "- [Baixar Instalador-Pets-Windows.zip](Instalador-Pets-Windows.zip)",
        "- [Instruções do instalador](INSTRUCOES-INSTALADOR.md)",
        "- [Checksums SHA-256](CHECKSUMS-SHA256.txt)",
        "",
    ]
    (REPO_ROOT / "CATALOGO.md").write_text("\n".join(lines), encoding="utf-8")


def write_checksums() -> None:
    manifest = _load_manifest()
    paths = [Path("Instalador-Pets-Windows.zip")]
    paths.extend(Path(str(pet["download"])) for pet in manifest["pets"])
    checksums = collect_sha256(REPO_ROOT, paths)
    (REPO_ROOT / "CHECKSUMS-SHA256.txt").write_text(
        render_sha256_file(checksums),
        encoding="utf-8",
    )


def main() -> int:
    write_catalog()
    write_checksums()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
