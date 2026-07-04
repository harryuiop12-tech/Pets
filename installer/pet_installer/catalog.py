from __future__ import annotations

import json
import shutil
import urllib.parse
import urllib.request
from dataclasses import dataclass
from pathlib import Path, PurePosixPath
from typing import Iterable

from .package import PET_ID_PATTERN


DEFAULT_CATALOG_URL = (
    "https://raw.githubusercontent.com/Rainbow-Hope/Pets/main/pets/manifest.json"
)
DEFAULT_DOWNLOAD_BASE_URL = (
    "https://raw.githubusercontent.com/Rainbow-Hope/Pets/main/"
)


class CatalogError(RuntimeError):
    """Raised when the public pet catalog cannot be loaded safely."""


@dataclass(frozen=True)
class CatalogPet:
    pet_id: str
    display_name: str
    description: str
    download_path: str
    preview_path: str

    @property
    def download_name(self) -> str:
        return PurePosixPath(self.download_path).name


def _safe_repo_path(value: str) -> str:
    path = PurePosixPath(value.replace("\\", "/"))
    if (
        not value
        or path.is_absolute()
        or any(part in {"", ".", ".."} for part in path.parts)
    ):
        raise CatalogError(f"Caminho inseguro no catalogo: {value}")
    return path.as_posix()


def _required_text(entry: dict[str, object], field: str) -> str:
    value = entry.get(field)
    if not isinstance(value, str) or not value.strip():
        raise CatalogError(f"Entrada do catalogo sem {field} valido.")
    return value.strip()


def _catalog_from_manifest(manifest: object) -> list[CatalogPet]:
    pets = manifest.get("pets") if isinstance(manifest, dict) else None
    if not isinstance(pets, list):
        raise CatalogError("O catalogo nao possui lista de pets.")

    result: list[CatalogPet] = []
    for raw in pets:
        if not isinstance(raw, dict):
            raise CatalogError("Entrada invalida no catalogo.")
        pet_id = _required_text(raw, "id")
        if not PET_ID_PATTERN.fullmatch(pet_id):
            raise CatalogError(f"ID invalido no catalogo: {pet_id}")
        result.append(
            CatalogPet(
                pet_id=pet_id,
                display_name=_required_text(raw, "displayName"),
                description=_required_text(raw, "description"),
                download_path=_safe_repo_path(_required_text(raw, "download")),
                preview_path=_safe_repo_path(_required_text(raw, "preview")),
            )
        )
    return result


def load_catalog(manifest_path: str | Path) -> list[CatalogPet]:
    path = Path(manifest_path)
    try:
        manifest = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise CatalogError(f"Nao foi possivel ler o catalogo: {exc}") from exc
    return _catalog_from_manifest(manifest)


def load_catalog_url(url: str = DEFAULT_CATALOG_URL) -> list[CatalogPet]:
    try:
        with urllib.request.urlopen(url, timeout=20) as response:
            payload = response.read().decode("utf-8")
        data = json.loads(payload)
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise CatalogError(f"Nao foi possivel baixar o catalogo: {exc}") from exc
    return _catalog_from_manifest(data)


def download_catalog_pet(
    pet: CatalogPet,
    destination_dir: str | Path,
    *,
    base_url: str = DEFAULT_DOWNLOAD_BASE_URL,
) -> Path:
    destination = Path(destination_dir)
    destination.mkdir(parents=True, exist_ok=True)
    output = destination / pet.download_name
    quoted_path = urllib.parse.quote(pet.download_path, safe="/")
    url = urllib.parse.urljoin(base_url, quoted_path)
    try:
        with urllib.request.urlopen(url, timeout=60) as response:
            with output.open("wb") as target:
                shutil.copyfileobj(response, target)
    except OSError as exc:
        if output.exists():
            output.unlink()
        raise CatalogError(f"Nao foi possivel baixar {pet.display_name}: {exc}") from exc
    return output


def installed_pet_ids(pets_root: str | Path) -> set[str]:
    root = Path(pets_root)
    if not root.is_dir():
        return set()
    ids: set[str] = set()
    for path in root.iterdir():
        if (
            path.is_dir()
            and PET_ID_PATTERN.fullmatch(path.name)
            and (path / "pet.json").is_file()
        ):
            ids.add(path.name)
    return ids


def pet_options(pets: Iterable[CatalogPet]) -> list[str]:
    return [f"{pet.display_name} ({pet.pet_id})" for pet in pets]
