from __future__ import annotations

import json
import tempfile
import unittest
from pathlib import Path

from installer.pet_installer.catalog import (
    CatalogError,
    download_catalog_pet,
    installed_pet_ids,
    load_catalog,
)
from installer.pet_installer.checksums import collect_sha256


class CatalogTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp_dir = tempfile.TemporaryDirectory()
        self.root = Path(self.temp_dir.name)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        (self.repo / "downloads").mkdir()
        (self.repo / "pets").mkdir()
        (self.repo / "downloads" / "rainbow-hope.zip").write_bytes(b"zip")
        (self.repo / "pets" / "rainbow-hope.gif").write_bytes(b"gif")
        (self.repo / "pets" / "manifest.json").write_text(
            json.dumps(
                {
                    "pets": [
                        {
                            "id": "rainbow-hope",
                            "displayName": "Rainbow Hope",
                            "description": "A pet.",
                            "download": "downloads/rainbow-hope.zip",
                            "preview": "pets/rainbow-hope.gif",
                        }
                    ]
                }
            ),
            encoding="utf-8",
        )

    def tearDown(self) -> None:
        self.temp_dir.cleanup()

    def test_load_catalog_rejects_paths_outside_repository(self) -> None:
        manifest = self.repo / "pets" / "manifest.json"
        data = json.loads(manifest.read_text(encoding="utf-8"))
        data["pets"][0]["download"] = "../secret.zip"
        manifest.write_text(json.dumps(data), encoding="utf-8")

        with self.assertRaisesRegex(CatalogError, "inseguro"):
            load_catalog(manifest)

    def test_load_catalog_reads_pet_entries(self) -> None:
        pets = load_catalog(self.repo / "pets" / "manifest.json")

        self.assertEqual(len(pets), 1)
        self.assertEqual(pets[0].pet_id, "rainbow-hope")
        self.assertEqual(pets[0].download_path, "downloads/rainbow-hope.zip")

    def test_download_catalog_pet_copies_from_base_url(self) -> None:
        pet = load_catalog(self.repo / "pets" / "manifest.json")[0]
        destination = self.root / "downloads"

        downloaded = download_catalog_pet(
            pet,
            destination,
            base_url=self.repo.as_uri() + "/",
        )

        self.assertEqual(downloaded, destination / "rainbow-hope.zip")
        self.assertEqual(downloaded.read_bytes(), b"zip")

    def test_download_catalog_pet_quotes_non_ascii_paths(self) -> None:
        (self.repo / "downloads" / "fusões").mkdir()
        (self.repo / "downloads" / "fusões" / "sardonyx.zip").write_bytes(b"fusion")
        manifest = self.repo / "pets" / "manifest.json"
        data = json.loads(manifest.read_text(encoding="utf-8"))
        data["pets"][0]["download"] = "downloads/fusões/sardonyx.zip"
        manifest.write_text(json.dumps(data), encoding="utf-8")
        pet = load_catalog(manifest)[0]

        downloaded = download_catalog_pet(
            pet,
            self.root / "fusion-downloads",
            base_url=self.repo.as_uri() + "/",
        )

        self.assertEqual(downloaded.read_bytes(), b"fusion")

    def test_installed_pet_ids_only_returns_valid_pet_folders(self) -> None:
        pets_root = self.root / "installed"
        (pets_root / "rainbow-hope").mkdir(parents=True)
        (pets_root / "rainbow-hope" / "pet.json").write_text("{}", encoding="utf-8")
        (pets_root / "broken").mkdir()

        self.assertEqual(installed_pet_ids(pets_root), {"rainbow-hope"})

    def test_collect_sha256_lists_relative_paths(self) -> None:
        checksums = collect_sha256(self.repo, [Path("downloads/rainbow-hope.zip")])

        self.assertEqual(checksums[0].relative_path, "downloads/rainbow-hope.zip")
        self.assertEqual(
            checksums[0].sha256,
            "4a70fe9aa6436e02c2dea340fbd1e352e4ef2d8ce6ca52ad25d4b95471fc8bf2",
        )


if __name__ == "__main__":
    unittest.main()
