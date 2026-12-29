from __future__ import annotations
import hashlib
import json
import os
from pathlib import Path
from typing import NamedTuple
from verify_html_performance_evidence import (
    Bundle, GitQuery, JsonObject, _array, _canonical_build_path, _object, _text, committed_records,
    digest, git, read_json, records_map, require, sha256,
)


class FixedEpochCandidateOrigin(NamedTuple):
    """Only the original candidate build identity; never a current release acceptance."""
    head: str
    binary_sha256: str
    snapshot_sha256: str
    lock_sha256: str
    artifact_sha256: str
    cargo_sha256: str
    rustc_sha256: str


def _fixed_epoch_git_records(root: Path, before: JsonObject, head: str, *,
                             git_query: GitQuery | None = None) -> dict[str, tuple[str, int]]:
    require(len(head) == 40 and all(char in "0123456789abcdef" for char in head)
            and git(root, "rev-parse", "--verify", head + "^{commit}", git_query=git_query).strip() == head,
            "fixed epoch commit differs")
    require(before.get("schema") == "krr-native-build-source-inventory-v1"
            and before.get("sourceManifestSchema") == "krr-native-build-source-manifest-v1"
            and before.get("head") == head and before.get("stableEndpoints") is True
            and before.get("untrackedPaths") == [] and before.get("missingTrackedPaths") == [],
            "fixed epoch source declaration differs")
    origin = _canonical_build_path(before.get("root"), "fixed epoch source root")
    require(".." not in origin.parts, "fixed epoch source root differs")
    def relative(value: object) -> str:
        path = _canonical_build_path(value, "fixed epoch tracked path")
        require(".." not in path.parts, "fixed epoch tracked path differs")
        if os.name == "nt":
            return path.relative_to(origin).as_posix()
        require(Path(path.anchor) == Path(origin.anchor), "fixed epoch tracked path differs")
        relative_path = os.path.relpath(path, origin)
        require(relative_path != os.pardir and not relative_path.startswith(os.pardir + os.sep),
                "fixed epoch tracked path differs")
        return Path(relative_path).as_posix()
    tracked = _array(before.get("trackedPaths"), "fixed tracked paths")
    tracked_paths = ({relative(value) for value in tracked} if os.name == "nt" else
                     {_text(value, "fixed epoch tracked path") for value in tracked})
    absolute = records_map(before.get("files"))
    require(len(tracked_paths) == len(tracked)
            and (os.name == "nt" or tracked_paths == absolute.keys()),
            "fixed epoch Git source differs")
    saved = {relative(path): value for path, value in absolute.items()}
    records = committed_records(root, head, git_query=git_query)
    require((os.name != "nt" or tracked_paths == records.keys())
            and len(saved) == len(absolute) and saved == records, "fixed epoch Git source differs")
    index = _object(before.get("index"), "fixed epoch index")
    digest(index.get("sha256"))
    unsigned = {key: value for key, value in before.items() if key != "inventoryDigest"}
    actual_digest = hashlib.sha256(json.dumps(unsigned, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
    require(before.get("inventoryDigest") == actual_digest, "fixed epoch source inventory digest differs")
    return records


class _BundleWithManifest:
    """Expose a bundle's own manifest only under its exact pinned identity."""
    def __init__(self, bundle: Bundle, manifest_ref: JsonObject) -> None:
        self.bundle = bundle
        self.manifest_ref = manifest_ref

    def file(self, reference: object) -> Path:
        if reference == self.manifest_ref:
            path = self.bundle.directory / "bundle.json"
            require(sha256(path) == self.manifest_ref["sha256"], "fixed epoch bundle SHA differs")
            return path
        return self.bundle.file(reference)

    def json(self, reference: object) -> JsonObject:
        return read_json(self.file(reference))
