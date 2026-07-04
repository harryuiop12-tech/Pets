from __future__ import annotations

import hashlib
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable


@dataclass(frozen=True)
class FileChecksum:
    relative_path: str
    sha256: str
    size_bytes: int


def _sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def collect_sha256(
    root: str | Path,
    relative_paths: Iterable[str | Path],
) -> list[FileChecksum]:
    repo_root = Path(root)
    checksums: list[FileChecksum] = []
    for relative in relative_paths:
        rel = Path(relative)
        full_path = repo_root / rel
        checksums.append(
            FileChecksum(
                relative_path=rel.as_posix(),
                sha256=_sha256(full_path),
                size_bytes=full_path.stat().st_size,
            )
        )
    return checksums


def render_sha256_file(checksums: Iterable[FileChecksum]) -> str:
    lines = [
        "# Checksums SHA-256",
        "",
        "Use este arquivo para conferir se o download veio completo.",
        "",
        "| Arquivo | Tamanho | SHA-256 |",
        "| --- | ---: | --- |",
    ]
    for checksum in checksums:
        lines.append(
            f"| `{checksum.relative_path}` | {checksum.size_bytes} bytes | `{checksum.sha256}` |"
        )
    return "\n".join(lines) + "\n"
