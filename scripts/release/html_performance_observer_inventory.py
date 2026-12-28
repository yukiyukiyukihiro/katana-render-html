from __future__ import annotations
import hashlib
import json
import os
from pathlib import PurePosixPath
import re
import stat
import tarfile
import html_performance_observer_artifact as artifact


def _object(pairs: list[tuple[str, object]]) -> dict[str, object]:
    result: dict[str, object] = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate manifest key")
        result[key] = value
    return result


def _path(value: object) -> str:
    if not isinstance(value, str):
        raise ValueError("member path is not text")
    path = PurePosixPath(value)
    if (not value or "\\" in value or path.is_absolute() or path.as_posix() != value
            or any(part in ("", ".", "..") for part in path.parts)):
        raise ValueError("noncanonical member path")
    return value


def _sha(value: object) -> str:
    if not isinstance(value, str) or re.fullmatch(r"[0-9a-f]{64}", value) is None:
        raise ValueError("invalid SHA256")
    return value


def _manifest(data: bytes, expected: str) -> dict[str, tuple[str, int, int]]:
    if hashlib.sha256(data).hexdigest() != _sha(expected):
        raise ValueError("manifest SHA differs")
    value = json.loads(data, object_pairs_hook=_object)
    if (not isinstance(value, dict) or set(value) != {"schema", "files"}
            or value["schema"] != artifact._SCHEMA or not isinstance(value["files"], list)):
        raise ValueError("manifest schema differs")
    records: dict[str, tuple[str, int, int]] = {}
    for row in value["files"]:
        if not isinstance(row, dict) or set(row) != {"path", "sha256", "size", "mode"}:
            raise ValueError("manifest row differs")
        path = _path(row["path"])
        mode, size = row["mode"], row["size"]
        if (path == artifact._MANIFEST_NAME or path in records or type(size) is not int or size < 0
                or not isinstance(mode, str) or re.fullmatch(r"[0-7]{4}", mode) is None):
            raise ValueError("manifest row invalid")
        records[path] = (_sha(row["sha256"]), size, int(mode, 8))
    if not records or "headless_shell" not in records or artifact._LICENSE_NAME not in records:
        raise ValueError("required observer files missing")
    return records


def _members(archive: tarfile.TarFile) -> dict[str, tarfile.TarInfo]:
    result: dict[str, tarfile.TarInfo] = {}
    for item in archive.getmembers():
        name = _path(item.name)
        if (name in result or item.type not in (tarfile.REGTYPE, tarfile.AREGTYPE)
                or item.sparse is not None or item.linkname or item.devmajor or item.devminor
                or item.uid != 0 or item.gid != 0 or item.uname != "" or item.gname != "" or item.mtime != 0
                or set(item.pax_headers) - {"path"}
                or ("path" in item.pax_headers and item.pax_headers["path"] != name)):
            raise ValueError("archive member or metadata invalid")
        result[name] = item
    return result


def _verify_inventory(root_fd: int, records: dict[str, tuple[str, int, int]]) -> None:
    directories: set[str] = set()
    for name in records:
        parts = PurePosixPath(name).parts
        directories.update("/".join(parts[:index]) for index in range(1, len(parts)))
    seen_files: set[str] = set()
    seen_directories: set[str] = set()

    def visit(directory_fd: int, prefix: str) -> None:
        with os.scandir(directory_fd) as entries:
            for entry in entries:
                relative = f"{prefix}/{entry.name}" if prefix else entry.name
                info = entry.stat(follow_symlinks=False)
                if stat.S_ISDIR(info.st_mode) and relative in directories:
                    seen_directories.add(relative)
                    child = os.open(entry.name, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW,
                                    dir_fd=directory_fd)
                    try:
                        visit(child, relative)
                    finally:
                        os.close(child)
                elif stat.S_ISREG(info.st_mode) and relative in records:
                    seen_files.add(relative)
                else:
                    raise ValueError("unexpected extracted member")

    visit(root_fd, "")
    if seen_files != set(records) or seen_directories != directories:
        raise ValueError("extracted inventory differs")


def _relative_path(value: str) -> str:
    normalized = value.strip()
    parts = normalized.split("/")
    if (
        not normalized
        or "\\" in normalized
        or normalized.startswith("/")
        or any(part in ("", "..") for part in parts)
    ):
        raise ValueError("runtime dependency path is not canonical and relative")
    canonical = "/".join(part for part in parts if part != ".")
    if not canonical:
        raise ValueError("runtime dependency path is empty after normalization")
    return canonical


def _runtime_paths(runtime_deps: bytes) -> list[str]:
    text = runtime_deps.decode("utf-8")
    values = [_relative_path(line) for line in text.splitlines()]
    if not values:
        raise ValueError("runtime dependency list is empty")
    return sorted(set(values))
