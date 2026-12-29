"""固定した移管元の Rust ソースから、責務分割後の全ファイルを再構成する。"""
from __future__ import annotations

import hashlib
from dataclasses import dataclass
from pathlib import PurePosixPath

from html_performance_harness_equivalence import ROOT, ReadBlob, Records, _checked_blob, _replace_once


@dataclass(frozen=True)
class Extraction:
    first: int
    last: int
    filename: str
    module: str
    exports: tuple[str, ...] = ()

    def declaration(self) -> str:
        declaration = f'#[path = "{self.filename}"]\nmod {self.module};\n'
        if self.module == "report":
            return declaration + ('use report::assert_report;\n#[cfg(feature = "candidate")]\n'
                                  'use report::assert_sample;\n')
        if self.exports:
            names = self.exports[0] if len(self.exports) == 1 else "{" + ", ".join(self.exports) + "}"
            declaration += f"use {self.module}::{names};\n"
        return declaration

    def contents(self, body: str) -> str:
        for name in self.exports:
            body = _replace_once(body, f"fn {name}(", f"pub(super) fn {name}(")
        if self.module == "report":
            body = _replace_once(body, "assert_report(report: &Value, inputs: &Inputs)",
                                 "assert_report(\n    report: &Value,\n    inputs: &Inputs,\n)")
        if self.module in {"resize", "rejections", "wire"}:
            body = body.replace("super::", "super::super::")
        if self.module == "identity":
            return "use super::{CatalogOperationPlan, HtmlBrowserViewport};\n\n" + body
        return "use super::*;\n\n" + body


# 範囲は移管元の固定コミットでの行番号（両端を含む）。候補側から期待値を取らない。
_SPLITS = {
    "src/measurement/catalog_evidence.rs": (
        Extraction(64, 127, "catalog_evidence_identity.rs", "identity", ("validate_catalog_report_identity",)),
    ),
    "src/measurement/catalog_evidence_tests.rs": (
        Extraction(112, 177, "catalog_evidence_operation_stream_tests.rs", "operation_stream", ("stream_for",)),
        Extraction(179, 252, "catalog_evidence_missing_fields_tests.rs", "missing_fields"),
    ),
    "src/measurement_tests.rs": (Extraction(184, 266, "measurement_resize_tests.rs", "resize"),),
    "src/operations/dispatch_tests.rs": (
        Extraction(103, 190, "dispatch_events_tests.rs", "events"),
        Extraction(221, 300, "dispatch_time_advance_tests.rs", "time_advance"),
    ),
    "src/operations_tests.rs": (Extraction(134, 252, "operations_rejections_tests.rs", "rejections"),),
    "src/options_tests.rs": (
        Extraction(109, 148, "options_viewport_tests.rs", "viewport"),
        Extraction(216, 295, "options_worker_tests.rs", "worker"),
    ),
    "tests/cli_execution.rs": (
        Extraction(73, 192, "cli_execution/report_assertions.rs", "report", ("assert_report", "assert_sample")),
    ),
    "tests/cli_execution/catalog_contract_test_support.rs": (
        Extraction(95, 155, "catalog_contract_test_support_wire_tests.rs", "wire", ("catalog_plan", "catalog_report")),
    ),
}


def split_records(fixed: Records, revision: str, read: ReadBlob) -> Records:
    expected: dict[str, tuple[str, int]] = {}

    def add(path: str, source: str) -> None:
        data = source.encode()
        expected[path] = hashlib.sha256(data).hexdigest(), len(data)

    for name, parts in _SPLITS.items():
        path = ROOT + name
        lines = _checked_blob(read, revision, path, fixed).decode().splitlines(keepends=True)
        for part in reversed(parts):
            region = slice(part.first - 1, part.last)
            child = PurePosixPath(path).parent / part.filename
            add(str(child), part.contents("".join(lines[region])))
            lines[region] = [part.declaration()]
        add(path, "".join(lines))
    return expected
