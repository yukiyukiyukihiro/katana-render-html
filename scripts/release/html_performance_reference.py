"""HTML性能比較基準の版・証跡identityを検証する型付きdomain loader。"""
from __future__ import annotations
import hashlib
import json
from collections.abc import Callable
from pathlib import Path
from html_performance_reference_identity import (
    JsonObject, GitQuery, FileResolver, REFERENCE_ROLE, REFERENCE_KIND, PARENT_HEAD,
    PARENT_SOURCE_SNAPSHOT_SHA256, PARENT_BINARY_SHA256, PARENT_LOCK_SHA256,
    PARENT_BUILD_ARTIFACT_SHA256, PARENT_CARGO_SHA256, PARENT_RUSTC_SHA256,
    PARENT_CONTEXT_BEFORE_SHA256, HISTORY_PATH, REFERENCE_BUILD_FIELDS, FilePin, ActiveReference,
    ReferenceParentProof, _require, _text, _sha, _unique_object,
)
from html_performance_reference_history_loader import (
    active_reference_at_commit, _active_record, _validate_memory_policy,
)
from html_performance_reference_files import _file_ref
from html_performance_reference_parent_loader import load_reference_parent_proof


def load_history_reference_proof(
    wrapper_path: Path, selection: ActiveReference, *, file_resolver: FileResolver,
    validate_build: Callable[[object, ActiveReference], dict[str, object]],
) -> ReferenceParentProof:
    """Bind a selected historical candidate to its original validated v3 build."""
    wrapper = json.loads(wrapper_path.read_text(encoding="utf8"), object_pairs_hook=_unique_object)
    if not isinstance(wrapper, dict):
        raise ValueError("history reference wrapper must be an object")
    role = "reference-history-" + selection.record_id
    _require(wrapper.get("schema") == "krr-html-performance-reference-history-v1"
             and wrapper.get("recordId") == selection.record_id
             and wrapper.get("role") == role
             and wrapper.get("referenceKind") == "accepted-history-candidate"
             and wrapper.get("originalArm") == "candidate"
             and wrapper.get("publishedSdk") is False
             and wrapper.get("parentHead") == selection.source_head,
             "history reference wrapper identity differs")
    refs: list[FilePin] = []
    def checked_ref(value: object, field: str, expected_sha: str) -> tuple[Path, str]:
        if not isinstance(value, dict):
            raise ValueError(field + " reference is missing")
        path = _text(value.get("path"), field + " path")
        checksum = _sha(value.get("sha256"), field + " SHA")
        _require(checksum == expected_sha, field + " pin differs")
        physical = file_resolver(value, field)
        _require(physical.is_file() and not physical.is_symlink()
                 and hashlib.sha256(physical.read_bytes()).hexdigest() == checksum,
                 field + " bytes differ")
        refs.append(FilePin(path, checksum))
        return physical, checksum
    manifest_path, _ = checked_ref(wrapper.get("sourceBundleManifest"), "source bundle manifest",
                                   selection.bundle_manifest_sha256)
    manifest = json.loads(manifest_path.read_text(encoding="utf8"), object_pairs_hook=_unique_object)
    _require(isinstance(manifest, dict) and manifest.get("schema") == "krr-html-performance-release-bundle-v1"
             and manifest.get("head") == selection.source_head, "reference source bundle identity differs")
    checked_ref(wrapper.get("verifierStdout"), "verifier stdout", selection.verifier_stdout_sha256)
    pins = selection.build_pins
    build_ref = wrapper.get("originalBuildArtifact")
    build, build_sha = checked_ref(build_ref, "original build", pins["buildArtifactSha256"])
    snapshot, snapshot_sha = checked_ref(wrapper.get("sourceSnapshot"), "source snapshot",
                                          pins["sourceSnapshotSha256"])
    binary_ref = wrapper.get("frozenBinary")
    if not isinstance(binary_ref, dict):
        raise ValueError("frozen binary reference is missing")
    binary, binary_sha = checked_ref(binary_ref, "frozen binary", pins["binarySha256"])
    context, _ = checked_ref(wrapper.get("parentContextBefore"), "context before", pins["contextBeforeSha256"])
    context_data = json.loads(context.read_text(encoding="utf8"), object_pairs_hook=_unique_object)
    if not isinstance(context_data, dict) or not isinstance(context_data.get("inputs"), list):
        raise ValueError("reference context input inventory differs")
    binary_rows = [row for row in context_data["inputs"]
                   if isinstance(row, dict) and row.get("path") == binary_ref.get("path")]
    _require(len(binary_rows) == 1 and binary_rows[0].get("sha256") == binary_sha,
             "reference context does not bind the frozen binary")
    validated = validate_build(build_ref, selection)
    for name, value in (("head", selection.source_head), ("binarySha256", binary_sha),
                        ("sourceSnapshotSha256", snapshot_sha), ("buildArtifactSha256", build_sha),
                        ("lockSha256", pins["lockSha256"]),
                        ("cargoExecutableSha256", pins["cargoExecutableSha256"]),
                        ("rustcExecutableSha256", pins["rustcExecutableSha256"])):
        _require(validated.get(name) == value, "reference validated build differs: " + name)
    del snapshot
    return ReferenceParentProof(role, "candidate", selection.source_head, snapshot_sha, binary_sha,
                                pins["lockSha256"], pins["cargoExecutableSha256"], build_sha,
                                hashlib.sha256(wrapper_path.read_bytes()).hexdigest(), tuple(refs),
                                build, binary, "accepted-history-candidate", selection.record_id)


def reference_parent_contract(proof: ReferenceParentProof) -> JsonObject:
    """Return the producer-facing contract while preserving original arm identity."""
    contract: JsonObject = {
        "role": proof.role,
        "armId": proof.role,
        "referenceKind": proof.reference_kind,
        "publishedSdk": False,
        "originalArm": proof.original_arm,
        "parentHead": proof.head,
        "sourceSnapshotSha256": proof.source_snapshot_sha256,
        "binarySha256": proof.binary_sha256,
        "lockSha256": proof.lock_sha256,
        "cargoExecutableSha256": proof.cargo_sha256,
        "originalBuildArtifactSha256": proof.original_build_artifact_sha256,
        "dependencyRefs": [{"path": pin.logical_path, "sha256": pin.sha256}
                           for pin in proof.dependency_refs],
    }
    if proof.record_id is not None:
        contract["recordId"] = proof.record_id
    return contract
