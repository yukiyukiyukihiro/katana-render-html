from __future__ import annotations
import re
import stat
from pathlib import Path
import verify_html_performance_evidence as gate


_NAMESPACE = "html-performance-retained"


_RUN = re.compile(r"run-[0-9a-f]{32}\Z")


_HISTORY = "docs/performance/html-performance-history.json"


_MANIFEST = "measurement/bundle/bundle.json"


_RECEIPT = "measurement/batch-receipt.json"


_CANDIDATE = "candidate.sha256"


_RETIREMENT = "reference-retirement.json"


def _directory(path: Path) -> None:
    gate.require(stat.S_ISDIR(path.lstat().st_mode) and not path.is_junction()
                 and path.resolve(strict=True) == path, "retention directory is not physical")


def _active_manifest(root: Path) -> str:
    history = gate.read_json(root / _HISTORY)
    active = gate._text(history.get("activeReferenceRecordId"), "active reference")
    records = [row for row in gate._objects(history.get("records"), "history records") if row.get("id") == active]
    gate.require(len(records) == 1, "active reference is missing or ambiguous")
    checksum = gate._text(records[0].get("bundleManifestSha256"), "active reference manifest SHA")
    gate.digest(checksum)
    return checksum


def _regular(path: Path) -> bool:
    return path.is_file() and not path.is_symlink() and path.resolve(strict=True) == path


def _sealed_candidate(run: Path, checksum: str) -> bool:
    receipt_path = run / _RECEIPT
    if not _regular(receipt_path):
        return False
    try:
        receipt = gate.read_json(receipt_path)
        schema = receipt.get("schema")
        if schema not in {"krr-html-performance-batch-receipt-v1",
                          "krr-html-performance-batch-receipt-v2",
                          "krr-html-performance-batch-receipt-v3"} or receipt.get("status") != "closed":
            return False
        completed = gate._array(receipt.get("completeConditionIds"), "completed conditions")
        bundle = gate._object(receipt.get("bundle"), "batch bundle")
        if bundle != {"path": str(run / _MANIFEST), "sha256": checksum}:
            return False
        if schema == "krr-html-performance-batch-receipt-v3":
            partial = gate._object(receipt.get("partialConditionRef"), "partial condition reference")
            path = Path(gate._text(partial.get("path"), "partial condition path"))
            digest = gate._text(partial.get("sha256"), "partial condition SHA")
            # 閉じた試行が次回に使われるため、完了条件が0件でも実ファイルを保持する。
            return (path.is_relative_to(run.parent) and _regular(path)
                    and gate.sha256(path) == digest)
    except (ValueError, OSError):
        return False
    return bool(completed)


def _formal_candidate(candidate: Path) -> bool:
    receipt = gate.read_json(candidate / _RECEIPT)
    completed = gate._array(receipt.get("completeConditionIds"), "completed conditions")
    conditions = receipt.get("conditionIds")
    if (receipt.get("formalAccepted") is True and isinstance(conditions, list)
            and len(conditions) == 84 and len(set(conditions)) == 84 and completed == conditions
            and _regular(candidate / "measurement/bundle/producer-verification.json")):
        from html_performance_remote_evidence import validate_producer_verification_receipt
        validate_producer_verification_receipt(candidate / "measurement/bundle",
                                               gate._text(receipt.get("head"), "batch HEAD"))
        return True
    return False


def _sealed_rejection(run: Path, checksum: str) -> bool:
    receipt_path = run / _RECEIPT
    if not _regular(receipt_path):
        return False
    try:
        receipt = gate.read_json(receipt_path)
        conditions = receipt.get("conditionIds")
        attempts = receipt.get("attempts")
        completed = receipt.get("completeConditionIds")
        schemas = {"krr-html-performance-batch-receipt-v2", "krr-html-performance-batch-receipt-v3"}
        return (receipt.get("schema") in schemas
                and receipt.get("status") == "closed"
                and receipt.get("policyAccepted") is False and receipt.get("formalAccepted") is False
                and isinstance(conditions, list) and bool(conditions)
                and all(isinstance(condition, str) for condition in conditions)
                and isinstance(completed, list)
                and all(isinstance(condition, str) for condition in completed)
                and set(completed) < set(conditions)
                and isinstance(attempts, list) and len(attempts) == len(conditions)
                and receipt.get("bundle") == {"path": str(run / _MANIFEST), "sha256": checksum})
    except ValueError:
        return False


def _candidate_dependencies(namespace: Path, candidate: Path) -> set[Path]:
    bundle = gate.Bundle(candidate / "measurement/bundle")
    dependencies: set[Path] = set()
    for original, (_, checksum) in bundle.files.items():
        path = Path(original)
        if not path.is_relative_to(namespace):
            continue
        relative = path.relative_to(namespace)
        gate.require(len(relative.parts) > 1 and _RUN.fullmatch(relative.parts[0]) is not None,
                     "invalid managed dependency path")
        run = namespace / relative.parts[0]
        if not run.exists() and not run.is_symlink():
            continue
        _directory(run)
        gate.require(_regular(path) and gate.sha256(path) == checksum,
                     "managed dependency missing or changed")
        dependencies.add(run)
    return dependencies
