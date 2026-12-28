from __future__ import annotations
import hashlib
from pathlib import Path
from html_performance_reference_identity import (
    _require, _text, _sha,
)


def _file_ref(value: object, label: str) -> tuple[Path, str]:
    if not isinstance(value, dict):
        raise ValueError(label + " must be an object")
    path = Path(_text(value.get("path"), label + " path"))
    checksum = _sha(value.get("sha256"), label + " SHA256")
    _require(path.is_absolute() and path.resolve() == path and path.is_file() and not path.is_symlink(),
             label + " must be a canonical regular file")
    actual = hashlib.sha256(path.read_bytes()).hexdigest()
    _require(actual == checksum, label + " bytes differ")
    return path, checksum
