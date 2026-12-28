"""Construct the GN observer manifest and package command."""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import stat
import sys
import tarfile
from collections.abc import Sequence

from html_performance_observer_artifact import (
    _LICENSE_NAME, _MANIFEST_NAME, _SCHEMA, _canonical_directory, _canonical_file, _hash_descriptor,
    _open_relative, _read_stable, _relative_state, _state, ArtifactSummary, FileRecord, StableInput,
)
from html_performance_observer_inventory import _runtime_paths


def _verify_stable_input(expected: StableInput) -> None:
    _data, current = _read_stable(expected.path)
    if current != expected:
        raise ValueError("input changed after inventory")


def _collect_file(root: Path, source_path: str, archive_path: str) -> FileRecord:
    descriptor = _open_relative(root, source_path)
    try:
        before = os.fstat(descriptor)
        if not stat.S_ISREG(before.st_mode):
            raise ValueError("archive input is not a regular file")
        checksum, size = _hash_descriptor(descriptor)
        after = os.fstat(descriptor)
        current = _relative_state(root, source_path)
        if _state(before) != _state(after) or _state(after) != current:
            raise ValueError("archive input changed while hashing")
        return FileRecord(
            root=root,
            source_path=source_path,
            archive_path=archive_path,
            sha256=checksum,
            size=size,
            mode=stat.S_IMODE(before.st_mode),
            state=_state(before),
        )
    finally:
        os.close(descriptor)


def _verify_record(expected: FileRecord) -> None:
    current = _collect_file(expected.root, expected.source_path, expected.archive_path)
    if current != expected:
        raise ValueError("archive input changed after writing")


def _verify_inputs(runtime_deps: StableInput, records: list[FileRecord]) -> None:
    _verify_stable_input(runtime_deps)
    for record in records:
        _verify_record(record)


def _manifest_bytes(records: list[FileRecord]) -> bytes:
    value = {
        "schema": _SCHEMA,
        "files": [
            {
                "path": record.archive_path,
                "sha256": record.sha256,
                "size": record.size,
                "mode": f"{record.mode:04o}",
            }
            for record in records
        ],
    }
    return (json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")) + "\n").encode(
        "utf-8"
    )


def _output_path(path: Path) -> Path:
    if (
        not path.is_absolute()
        or path.parent.resolve(strict=True) != path.parent
        or path.resolve(strict=False) != path
        or not path.parent.is_dir()
    ):
        raise ValueError("output path is not canonical")
    return path


def create_artifact(
    runtime_deps: Path,
    gn_out: Path,
    license_file: Path,
    archive_path: Path,
    manifest_path: Path,
) -> ArtifactSummary:
    from html_performance_observer_archive import _write_outputs

    runtime_deps = _canonical_file(runtime_deps)
    gn_out = _canonical_directory(gn_out)
    license_file = _canonical_file(license_file)
    if license_file.name != _LICENSE_NAME:
        raise ValueError("license input has an unexpected name")
    archive_path = _output_path(archive_path)
    manifest_path = _output_path(manifest_path)
    if archive_path == manifest_path:
        raise ValueError("archive and manifest outputs must differ")

    runtime_data, runtime_snapshot = _read_stable(runtime_deps)
    paths = _runtime_paths(runtime_data)
    if _LICENSE_NAME in paths or _MANIFEST_NAME in paths:
        raise ValueError("runtime dependency collides with a fixed archive member")
    records = [_collect_file(gn_out, value, value) for value in paths]
    license_root = _canonical_directory(license_file.parent)
    records.append(_collect_file(license_root, license_file.name, _LICENSE_NAME))
    records.sort(key=lambda record: record.archive_path)
    manifest = _manifest_bytes(records)
    archive_sha256, manifest_sha256 = _write_outputs(
        archive_path,
        manifest_path,
        runtime_snapshot,
        records,
        manifest,
    )
    return ArtifactSummary(
        archive_sha256=archive_sha256,
        manifest_sha256=manifest_sha256,
        file_count=len(records),
    )


def main(arguments: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--runtime-deps", type=Path, required=True)
    parser.add_argument("--gn-out", type=Path, required=True)
    parser.add_argument("--license-file", type=Path, required=True)
    parser.add_argument("--archive", type=Path, required=True)
    parser.add_argument("--manifest", type=Path, required=True)
    args = parser.parse_args(arguments)
    try:
        result = create_artifact(
            args.runtime_deps,
            args.gn_out,
            args.license_file,
            args.archive,
            args.manifest,
        )
    except (OSError, ValueError, RuntimeError, tarfile.TarError) as error:
        reason = (
            error.strerror or "filesystem operation failed"
            if isinstance(error, OSError)
            else str(error)
        )
        print(
            f"observer artifact creation failed: {type(error).__name__}: {reason}",
            file=sys.stderr,
        )
        return 1
    print(
        json.dumps(
            {
                "archiveSha256": result.archive_sha256,
                "manifestSha256": result.manifest_sha256,
                "fileCount": result.file_count,
            },
            sort_keys=True,
        )
    )
    return 0
