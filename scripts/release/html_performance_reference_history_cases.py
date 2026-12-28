from __future__ import annotations
import hashlib
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import html_performance_reference as reference

from html_performance_reference_test_support import ReferenceTestFixtures, _write

class ActiveReferenceHistoryTest(ReferenceTestFixtures, unittest.TestCase):
    def test_history_wrapper_binds_selected_candidate_and_rejects_role_or_pin_changes(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary).resolve()
            binary = root / "binary"
            binary.write_bytes(b"binary")
            binary_pin = {"path": str(binary), "sha256": hashlib.sha256(binary.read_bytes()).hexdigest()}
            snapshot_pin = _write(root / "snapshot.json", {"records": []})
            build_pin = _write(root / "build.json", {"arm": "candidate"})
            context_pin = _write(root / "context.json", {"inputs": [binary_pin]})
            manifest_pin = _write(root / "bundle.json", {
                "schema": "krr-html-performance-release-bundle-v1", "head": "1" * 40})
            stdout_pin = _write(root / "stdout.json", {"acceptance": True})
            pins = {field: "4" * 64 for field in reference.REFERENCE_BUILD_FIELDS}
            pins.update({"binarySha256": binary_pin["sha256"], "sourceSnapshotSha256": snapshot_pin["sha256"],
                         "buildArtifactSha256": build_pin["sha256"], "contextBeforeSha256": context_pin["sha256"]})
            selection = reference.ActiveReference("first", "1" * 40, manifest_pin["sha256"],
                                                  stdout_pin["sha256"], pins)
            wrapper: dict[str, object] = {
                "schema": "krr-html-performance-reference-history-v1", "recordId": "first",
                "role": "reference-history-first", "referenceKind": "accepted-history-candidate",
                "originalArm": "candidate", "publishedSdk": False, "parentHead": "1" * 40,
                "sourceBundleManifest": manifest_pin, "verifierStdout": stdout_pin,
                "originalBuildArtifact": build_pin, "sourceSnapshot": snapshot_pin,
                "frozenBinary": binary_pin, "parentContextBefore": context_pin,
            }
            wrapper_path = root / "wrapper.json"
            validated: dict[str, object] = {"head": "1" * 40, **pins}
            def resolve(value: object, _label: str) -> Path:
                assert isinstance(value, dict)
                path = value.get("path")
                assert isinstance(path, str)
                return Path(path)
            def validate(_value: object, _selection: reference.ActiveReference) -> dict[str, object]:
                return validated
            for field, replacement in ((None, None), ("role", "reference-parent-371274ed"),
                                       ("originalArm", "baseline"), ("recordId", "other")):
                with self.subTest(field=field):
                    current = dict(wrapper)
                    if field is not None:
                        current[field] = replacement
                    _write(wrapper_path, current)
                    if field is None:
                        result = reference.load_history_reference_proof(
                            wrapper_path, selection, file_resolver=resolve, validate_build=validate)
                        self.assertEqual(result.role, "reference-history-first")
                        self.assertEqual(result.binary_sha256, binary_pin["sha256"])
                    else:
                        with self.assertRaises(ValueError):
                            reference.load_history_reference_proof(
                                wrapper_path, selection, file_resolver=resolve, validate_build=validate)
            _write(wrapper_path, wrapper)
            validated["binarySha256"] = "0" * 64
            with self.assertRaisesRegex(ValueError, "validated build differs"):
                reference.load_history_reference_proof(
                    wrapper_path, selection, file_resolver=resolve, validate_build=validate)
