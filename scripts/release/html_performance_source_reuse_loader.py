from __future__ import annotations
from collections.abc import Callable, Mapping, Sequence
from html_performance_source_reuse_binary_review import SourceReuseContext
from html_performance_source_reuse_binary_review import reviewed_svg_provenance_change
from html_performance_source_reuse_change_checker import _specific_source_changes
from html_performance_source_reuse_cohort_changes import equivalent_program_records
from html_performance_source_reuse_contract import ALLOWED
from html_performance_source_reuse_contract import GitBytes
from html_performance_source_reuse_contract import GitText
from html_performance_source_reuse_contract import Records
from html_performance_source_reuse_contract import TEST_ANCHOR_SHA
from html_performance_source_reuse_contract import TEST_LOGGER
from html_performance_source_reuse_contract import TEST_PARENT
from html_performance_source_reuse_contract import TEST_PARENT_SHA
from html_performance_source_reuse_contract import TEST_PATHS
from html_performance_source_reuse_contract import _publication_gate_changes
from html_performance_source_reuse_contract import _zero_scroll_policy_changes
from html_performance_source_reuse_review_modes import _modes
from html_performance_source_reuse_review_modes import _reviewed_frozen_release_programs
from html_performance_source_reuse_review_modes import _reviewed_parse5_cohort
from pathlib import Path
import hashlib

def validate_reuse_source(root: Path, measured_head: str, current: Records,
                          measured: Records, git_text: GitText,
                          git_bytes: GitBytes, *, allow_test_changes: bool = False,
                          program_records: Mapping[str, tuple[str, int]] | None = None,
                          program_modes: Mapping[str, str] | None = None,
                          same_binary_rust: bool = False,
                          allow_zero_scroll_reassessment: bool = False) -> SourceReuseContext:
    eligible = git_text(("rev-parse", "HEAD")).strip()
    if git_text(("merge-base", measured_head, eligible)).strip() != measured_head:
        raise ValueError("measured HEAD is not an ancestor")
    if git_text(("status", "--porcelain=v1", "--untracked-files=all")):
        raise ValueError("release source is dirty or untracked")
    old_modes = _modes(git_bytes(("ls-tree", "-r", "-z", measured_head)))
    new_modes = _modes(git_bytes(("ls-tree", "-r", "-z", eligible)))
    if (program_records is None) != (program_modes is None):
        raise ValueError("program source proof is incomplete")
    def is_program(path: str) -> bool:
        return path.startswith("scripts/") or path == "Justfile"
    if program_records is not None and program_modes is not None:
        if (not equivalent_program_records(
                {path: value for path, value in current.items() if is_program(path)}, program_records)
                or {path: value for path, value in new_modes.items() if is_program(path)} != program_modes):
            raise ValueError("current measurement program differs from authenticated program")
    parse5_cohort = same_binary_rust and _reviewed_parse5_cohort(
        root, measured_head, current, measured, old_modes, new_modes, git_bytes,
    )
    if same_binary_rust and any(
        path.rsplit("/", 1)[-1] in {"Cargo.lock", "bun.lock", "bun.lockb",
                                    "package-lock.json", "pnpm-lock.yaml", "yarn.lock"}
        and measured.get(path) != current.get(path)
        and not (path == "bun.lock" and parse5_cohort)
        for path in set(measured) | set(current)
    ):
        raise ValueError("lockfile differs")
    provenance = "crates/katana-render-runtime/vendor/svg-engine/PROVENANCE.json"
    metadata_changes: set[str] = set()
    provenance_program = "scripts/runtime-assets/svg-engine-provenance.ts"
    projected_program = ("f57f6244c0b4557592b0a2b2eaca20ca0906d27deff4c20796e6025b9def57a5", 5233)
    provenance_changed = measured.get(provenance) != current.get(provenance)
    vendor_prefix = "crates/katana-render-runtime/vendor/svg-engine/"
    vendor_rust_changed = any(
        path.startswith(vendor_prefix) and path.endswith(".rs")
        and measured.get(path) != current.get(path)
        for path in set(measured) | set(current)
    )
    if same_binary_rust and (provenance_changed or vendor_rust_changed
                             or current.get(provenance_program) == projected_program):
        if not reviewed_svg_provenance_change(measured, current, old_modes, new_modes):
            raise ValueError("SVG engine provenance cohort differs")
        if provenance_changed:
            metadata_changes.add(provenance)
    approved_changes, new_test_files = _specific_source_changes(
        root, measured_head, current, measured, old_modes, new_modes, git_bytes,
        allow_test_changes=allow_test_changes, same_binary_rust=same_binary_rust,
    )
    approved_changes.update(_publication_gate_changes(
        measured_head, current, measured, old_modes, new_modes,
    ))
    reassessment_changes = (_zero_scroll_policy_changes(
        measured_head, current, measured, old_modes, new_modes,
    ) if allow_zero_scroll_reassessment else set())
    frozen_release_programs = (_reviewed_frozen_release_programs(
        root, measured_head, current, measured, old_modes, new_modes, git_bytes,
    ) if program_records is None else set())
    def binary_rust_path(path: str) -> bool:
        parts = path.split("/")
        product = len(parts) >= 4 and parts[0] == "crates" and parts[2] == "src"
        vendor = (len(parts) >= 6 and parts[:4] == [
            "crates", "katana-render-runtime", "vendor", "svg-engine",
        ] and parts[4] in {"usvg", "resvg"})
        return (product or vendor) and path.endswith(".rs") and parts[-1] != "build.rs"
    rust_changes = {path for path in set(current) | set(measured)
                    if same_binary_rust and binary_rust_path(path)
                    and (current.get(path) != measured.get(path)
                         or old_modes.get(path) != new_modes.get(path))}
    if any(mode != "100644" for path in rust_changes
           for mode in (old_modes.get(path), new_modes.get(path)) if mode is not None):
        raise ValueError("changed Rust source mode differs")
    old_checked = {path: mode for path, mode in old_modes.items()
                   if (program_records is None or not is_program(path)) and path not in rust_changes}
    new_checked = {path: mode for path, mode in new_modes.items()
                   if (program_records is None or not is_program(path)) and path not in new_test_files
                   and path not in rust_changes}
    measured_checked = {path for path in measured
                        if (program_records is None or not is_program(path)) and path not in rust_changes}
    current_checked = {path for path in current
                       if (program_records is None or not is_program(path)) and path not in new_test_files
                       and path not in rust_changes}
    if (old_checked != new_checked or current_checked != measured_checked
            or set(current) != set(new_modes) or set(measured) != set(old_modes)):
        raise ValueError("source membership or mode differs")
    changed = tuple(sorted(path for path in set(current) | set(measured)
                           if current.get(path) != measured.get(path)
                           or old_modes.get(path) != new_modes.get(path)))
    program_changes = reassessment_changes | frozen_release_programs | {
        path for path in changed if program_records is not None and is_program(path)
    }
    test_changes = set(changed) - ALLOWED - program_changes - approved_changes - rust_changes - metadata_changes
    if test_changes:
        if not allow_test_changes or not test_changes <= TEST_PATHS | {TEST_PARENT}:
            raise ValueError("source changes exceed documentation allowance")
        # WHY: 事前にcfg(test)接続を確認したsource以外は候補にしない。
        parent = (root / TEST_PARENT).read_text(encoding="utf8")
        previous = git_text(("show", measured_head + ":" + TEST_PARENT))
        previous_sha = hashlib.sha256(previous.encode()).hexdigest()
        if (previous_sha not in TEST_PARENT_SHA
                or measured.get(TEST_PARENT, (None,))[0] != previous_sha):
            raise ValueError("test-only parent baseline differs")
        if TEST_PARENT in test_changes:
            if parent.count(TEST_LOGGER) != 1 or parent.replace(TEST_LOGGER, "", 1) != previous:
                raise ValueError("test-only parent delta differs")
        if any(measured.get(path, (None,))[0] != checksum
               or current.get(path, (None,))[0] != checksum
               for path, checksum in TEST_ANCHOR_SHA.items()):
            raise ValueError("test-only connection baseline differs")
    if any(old_modes.get(path) != "100644" for path in changed
           if path not in program_changes and path not in new_test_files and path not in rust_changes):
        raise ValueError("changed source is not a regular non-executable file")
    for name, (checksum, size) in current.items():
        path = root / name
        if (not path.is_file() or path.is_symlink() or path.resolve() != path
                or path.stat().st_size != size
                or hashlib.sha256(path.read_bytes()).hexdigest() != checksum):
            raise ValueError("working source differs from current committed tree: " + name)
    return SourceReuseContext(measured_head, eligible, dict(measured), changed,
                              bool(test_changes or new_test_files or rust_changes), bool(program_changes))
