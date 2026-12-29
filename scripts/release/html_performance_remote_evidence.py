"""Strict validation of authenticated remote performance transport."""
from __future__ import annotations
from pathlib import Path
import html_performance_owner_lock
import html_performance_reference as reference_domain
from verify_html_performance_evidence import (
    Bundle, FileReader, GitQuery, HARNESS_ROOT, HistoricalBuildReader, JsonObject, LOCK_SHA,
    _canonical_build_path, _historical_reference_source, _object, _source_for_validation, _text,
    current_source, digest, git, read_json, require, selected_historical_lock, sha256,
)
from html_performance_remote_transport import (
    extract_remote_transport, validate_producer_verification_receipt,
)
from html_performance_remote_candidate_proof import _validate_transported_candidate_body
from html_performance_remote_epoch import (
    FixedEpochCandidateOrigin, _fixed_epoch_git_records, _BundleWithManifest,
)


def validate_remote_candidate_build(bundle: FileReader, root: Path, reference: object, head: str, *,
                                    historical: reference_domain.ActiveReference | None = None,
                                    controller_reuse_context: object = None,
                                    git_query: GitQuery | None = None) -> JsonObject:
    """Inspect transported candidate build bytes; callers must independently authenticate the artifact."""
    proof_path = bundle.file(reference)
    proof = read_json(proof_path)
    require(proof.get("schema") == "krr-html-performance-build-artifact-v3"
            and proof.get("arm") == "candidate" and proof.get("buildExit") == 0,
            "remote candidate build role differs")
    before = bundle.json(proof.get("sourceBeforeRef"))
    require(before.get("head") == head, "remote candidate source HEAD differs")
    records = (current_source(root, before, git_query=git_query) if historical is None else
               _historical_reference_source(root, before, historical, git_query=git_query))
    logical_root = _canonical_build_path(before.get("root"), "producer source root")
    controller_root = logical_root
    if proof.get("referenceRole") == "fresh-history-source":
        from html_performance_source_materialization import verify_transported_source_proof
        if historical is None:
            raise ValueError("fresh remote build requires the selected reference")
        controller_ref = _object(proof.get("controllerSourceBeforeRef"), "remote controller source")
        controller_pin = {"path": _text(controller_ref.get("path"), "controller source path"),
                          "sha256": _text(controller_ref.get("sha256"), "controller source SHA")}
        controller_before = bundle.json(controller_ref)
        _source_for_validation(root, controller_before, git_query=git_query,
                               reuse_context=controller_reuse_context)
        controller_root = _canonical_build_path(controller_before.get("root"), "controller source root")
        selected_proof = bundle.json(proof.get("selectedSourceProofRef"))
        require(verify_transported_source_proof(root, historical, controller_pin, selected_proof,
                                               controller_root, file_resolver=bundle.file,
                                               git_query=git_query) == records
                and selected_proof.get("materializedRoot") == str(logical_root),
                "remote fresh source proof differs")
    else:
        require(proof.get("referenceRole") is None, "unknown remote build role")
    historical_lock = (None if historical is None else
                       selected_historical_lock(root, historical, git_query=git_query))
    owner_lock: tuple[bytes, str] | None = None
    current_lock_sha = sha256(root / HARNESS_ROOT / "Cargo.lock")
    if current_lock_sha != LOCK_SHA:
        admitted_lock = html_performance_owner_lock.admit_owner_harness_lock(root)
        require(admitted_lock[1] == current_lock_sha, "current lock pin differs")
        if historical is None:
            require(proof.get("lockSha256") == admitted_lock[1], "unapproved owner harness lock")
            owner_lock = admitted_lock
    return _validate_transported_candidate_body(
        bundle, proof_path, proof, head, records, logical_root, controller_root,
        root / HARNESS_ROOT, historical_lock=historical_lock, owner_lock=owner_lock,
    )


def validate_fixed_epoch_candidate_origin_reader(
    reader: FileReader, root: Path, manifest_ref: JsonObject, artifact_ref: JsonObject,
    expected_head: str, *, git_query: GitQuery | None = None,
) -> FixedEpochCandidateOrigin:
    """Authenticate the old build through its pinned transport, not current acceptance."""
    require(set(manifest_ref) == {"path", "sha256"} and set(artifact_ref) == {"path", "sha256"},
            "fixed epoch reference fields differ")
    manifest_sha = _text(manifest_ref.get("sha256"), "fixed epoch manifest SHA")
    artifact_sha = _text(artifact_ref.get("sha256"), "fixed epoch artifact SHA")
    digest(manifest_sha)
    digest(artifact_sha)
    # HistoricalBuildReader confines every resolution to this exact manifest's original pins.
    selection = reference_domain.ActiveReference("fixed-epoch", expected_head, manifest_sha, "", {})
    scoped = HistoricalBuildReader(reader, manifest_ref, selection)
    proof_path = scoped.file(artifact_ref)
    proof = read_json(proof_path)
    require(proof.get("schema") == "krr-html-performance-build-artifact-v3"
            and proof.get("arm") == "candidate" and proof.get("buildExit") == 0
            and proof.get("referenceRole") is None, "fixed epoch candidate build role differs")
    before = scoped.json(proof.get("sourceBeforeRef"))
    records = _fixed_epoch_git_records(root, before, expected_head, git_query=git_query)
    lock_sha = records.get(HARNESS_ROOT + "Cargo.lock", (None,))[0]
    digest(lock_sha)
    if not isinstance(lock_sha, str):
        raise ValueError("fixed epoch lock is missing")
    logical_root = _canonical_build_path(before.get("root"), "fixed epoch source root")
    lock_text = git(root, "show", expected_head + ":" + HARNESS_ROOT + "Cargo.lock", git_query=git_query)
    result = _validate_transported_candidate_body(
        scoped, proof_path, proof, expected_head, records, logical_root, logical_root, root / HARNESS_ROOT,
        historical_lock=(lock_text.encode("utf8"), lock_sha),
    )
    require(sha256(reader.file(manifest_ref)) == manifest_sha
            and sha256(scoped.file(artifact_ref)) == artifact_sha
            and _fixed_epoch_git_records(root, before, expected_head, git_query=git_query) == records,
            "fixed epoch inputs changed during validation")
    return FixedEpochCandidateOrigin(
        expected_head, _text(result.get("binarySha256"), "fixed binary SHA"),
        _text(result.get("sourceSnapshotSha256"), "fixed snapshot SHA"),
        _text(result.get("lockSha256"), "fixed lock SHA"),
        _text(result.get("buildArtifactSha256"), "fixed artifact SHA"),
        _text(result.get("cargoExecutableSha256"), "fixed cargo SHA"),
        _text(result.get("rustcExecutableSha256"), "fixed rustc SHA"),
    )


def validate_fixed_epoch_candidate_origin(
    directory: Path, root: Path, manifest_sha256: str, artifact_path: str,
    artifact_sha256: str, expected_head: str, *, git_query: GitQuery | None = None,
) -> FixedEpochCandidateOrigin:
    """Verify original transported build and Git source without evaluating current source."""
    digest(manifest_sha256)
    digest(artifact_sha256)
    require(sha256(directory / "bundle.json") == manifest_sha256, "fixed epoch bundle SHA differs")
    bundle = Bundle(directory)
    require(bundle.manifest.get("head") == expected_head, "fixed epoch bundle HEAD differs")
    artifact_ref = bundle.relative_reference(artifact_path, artifact_sha256)
    manifest_ref: JsonObject = {"path": str(bundle.directory / "bundle.json"), "sha256": manifest_sha256}
    return validate_fixed_epoch_candidate_origin_reader(
        _BundleWithManifest(bundle, manifest_ref), root, manifest_ref, artifact_ref,
        expected_head, git_query=git_query,
    )


def validate_remote_history_baseline(bundle: Bundle, root: Path, expected: JsonObject, head: str) -> JsonObject:
    """Bind a transported historical baseline to the active committed reference."""
    from verify_html_performance_evidence import baseline_arm_id, git

    def query(path: Path, args: tuple[str, ...]) -> str:
        return git(path, *args)
    selection = reference_domain.active_reference_at_commit(root, head, query, allow_legacy_missing=True)
    if selection is None:
        raise ValueError("remote history reference is unavailable")
    role = "reference-history-" + selection.record_id
    require(baseline_arm_id(expected) == role, "remote baseline is not the active history reference")
    contract = _object(expected.get("referenceParent"), "remote reference contract")
    wrapper = bundle.file(contract.get("wrapperRef"))
    wrapper_data = read_json(wrapper)
    history = HistoricalBuildReader(bundle, wrapper_data.get("sourceBundleManifest"), selection)

    def resolve(value: object, label: str) -> Path:
        return bundle.file(value) if label in {"source bundle manifest", "verifier stdout"} else history.file(value)

    def validate(value: object, active: reference_domain.ActiveReference) -> JsonObject:
        return validate_remote_candidate_build(history, root, value, active.source_head, historical=active)

    proof = reference_domain.load_history_reference_proof(wrapper, selection, file_resolver=resolve,
                                                          validate_build=validate)
    arm = _object(_object(expected.get("arms"), "remote arms").get(role), "remote baseline arm")
    require(contract.get("recordId") == selection.record_id and contract.get("parentHead") == selection.source_head
            and contract.get("binarySha256") == proof.binary_sha256
            and arm.get("binary_sha256") == proof.binary_sha256
            and arm.get("source_snapshot_sha256") == proof.source_snapshot_sha256
            and arm.get("lock_sha256") == proof.lock_sha256,
            "remote history baseline proof differs")
    return {"binarySha256": proof.binary_sha256, "sourceSnapshotSha256": proof.source_snapshot_sha256,
            "lockSha256": proof.lock_sha256, "head": proof.head,
            "buildArtifactSha256": proof.wrapper_sha256}
