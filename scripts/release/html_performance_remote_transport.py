from __future__ import annotations
import zipfile
from pathlib import (
    Path, PurePosixPath,
)
from verify_html_performance_evidence import (
    Bundle, JsonObject, _object, _objects, _require_formal_release_result, read_json, require, sha256,
)


def extract_remote_transport(directory: Path, archive: Path, expected_head: str) -> None:
    """Verify only the acquired transport envelope, without asserting performance acceptance."""
    with zipfile.ZipFile(archive) as zipped:
        seen: set[Path] = set()
        names: set[str] = set()
        for entry in zipped.infolist():
            relative = PurePosixPath(entry.filename)
            path = (directory / entry.filename).resolve()
            require(not relative.is_absolute() and all(part not in {".", ".."} for part in relative.parts)
                    and path.is_relative_to(directory.resolve()) and path not in seen
                    and path != archive.resolve() and path != (directory / "acquisition.json").resolve()
                    and (entry.external_attr >> 16) & 0o170000 != 0o120000,
                    "unsafe/duplicate archive path")
            seen.add(path)
            if not entry.is_dir():
                names.add(relative.as_posix())
        zipped.extractall(directory)
    bundle = Bundle(directory)
    require(bundle.manifest.get("head") == expected_head, "remote bundle HEAD differs")
    allowed = {"bundle.json", *bundle.relative_files}
    if "producer-verification.json" in names:
        allowed.add("producer-verification.json")
    require(names == allowed, "remote bundle archive inventory differs")


def validate_producer_verification_receipt(directory: Path, expected_head: str) -> JsonObject:
    """Check the producer result binding; authentication and remote recomputation are separate."""
    bundle = Bundle(directory)
    path = directory / "producer-verification.json"
    require(path.is_file() and not path.is_symlink(), "producer verification receipt is missing")
    receipt = read_json(path)
    require(set(receipt) == {"schema", "role", "head", "bundleManifestSha256", "result"}
            and receipt.get("schema") == "krr-html-performance-producer-verification-v1"
            and receipt.get("role") == "producer-formal-verification"
            and receipt.get("head") == expected_head == bundle.manifest.get("head")
            and receipt.get("bundleManifestSha256") == sha256(directory / "bundle.json"),
            "producer verification receipt identity differs")
    result = _object(receipt.get("result"), "producer verification result")
    require(result.get("head") == expected_head and result.get("conditions") == 84
            and result.get("candidateConditions") == 84
            and result.get("checks") == 1680
            and len(_objects(bundle.manifest.get("attempts"), "viewport attempts")) == 84,
            "producer verification result scope differs")
    _require_formal_release_result(result)
    return result
