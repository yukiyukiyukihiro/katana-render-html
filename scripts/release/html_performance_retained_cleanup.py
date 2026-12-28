from __future__ import annotations
import os
import shutil
from pathlib import Path
import verify_html_performance_evidence as gate
from html_performance_retained_inventory import (
    _RUN, _MANIFEST, _RECEIPT, _CANDIDATE, _directory, _regular, _sealed_candidate, _formal_candidate,
    _sealed_rejection, _candidate_dependencies,
)


def _prune(namespace: Path, active: str, *, newest: Path | None = None) -> Path | None:
    from html_production_capacity_api import load_shared_capacity_module

    capacity = load_shared_capacity_module("cargo_capacity_guard")

    reserved: set[Path] = set()
    for raw in capacity.collect_protected_references([], os.environ.get("CARGO_CAPACITY_PROTECTED_REFS")):
        path = Path(raw)
        resolved = path.resolve(strict=True)
        reserved.update((path, resolved))

    def protected(path: Path) -> bool:
        return any(ref.is_relative_to(path) or path.is_relative_to(ref) for ref in reserved)

    runs = [run for run in namespace.iterdir() if _RUN.fullmatch(run.name)]
    marked: list[Path] = []
    candidates: list[Path] = []
    rejections: list[Path] = []
    for run in runs:
        _directory(run)
        manifest = run / _MANIFEST
        if not _regular(manifest):
            continue
        checksum = gate.sha256(manifest)
        marker = run / _CANDIDATE
        if checksum == active:
            if not protected(marker):
                marker.unlink(missing_ok=True)
            marked.append(run)
            continue
        if _sealed_candidate(run, checksum):
            if run == newest and not protected(marker):
                with marker.open("x", encoding="ascii") as output:
                    output.write(checksum)
            if _regular(marker) and marker.read_bytes() == checksum.encode("ascii"):
                candidates.append(run)
        if _sealed_rejection(run, checksum):
            rejections.append(run)
    candidate = newest if newest in candidates else max(
        candidates, key=lambda run: ((run / _RECEIPT).stat().st_mtime_ns, run.name), default=None,
    )
    baseline = min(marked, default=None)
    rejection = max(rejections, key=lambda run: ((run / _RECEIPT).stat().st_mtime_ns, run.name), default=None)
    try:
        formal_candidates = [run for run in candidates if _formal_candidate(run)]
        formal = max(formal_candidates, key=lambda run: ((run / _RECEIPT).stat().st_mtime_ns, run.name),
                     default=None)
        if (rejection is not None and formal is not None
                and (formal / _RECEIPT).stat().st_mtime_ns > (rejection / _RECEIPT).stat().st_mtime_ns):
            rejection = None
        dependencies = (_candidate_dependencies(namespace, candidate)
                        if candidate is not None and candidate != formal else set())
        if rejection is not None:
            dependencies.update(_candidate_dependencies(namespace, rejection))
    except (ValueError, OSError, KeyError, TypeError):
        # 参照が壊れている場合は安全に削除対象を特定できない。
        return None
    for run in runs:
        if (run not in (baseline, candidate, formal, rejection) and run not in dependencies
                and not protected(run)):
            shutil.rmtree(run)
    if formal is None or formal == candidate:
        return candidate
    return None
