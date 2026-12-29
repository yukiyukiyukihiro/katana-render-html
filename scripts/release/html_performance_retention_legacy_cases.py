from __future__ import annotations
import json
import html_performance_retention_evidence as evidence
import verify_html_performance_evidence as gate
from html_performance_retention_evidence_fixture import (
    Fixture, SECRET_MARKER,
)


class RetentionLegacyTest(Fixture):
    def test_legacy_bundle_validates_and_rejects_source_environment_and_worker_mismatch(self) -> None:
        bundle, expected = self.legacy_bundle("valid")
        self.assertEqual(evidence.read_retained_rss(bundle, expected), list(map(float, range(1005, 1030))))
        observation = bundle.json(expected["memoryRetentionRef"])
        lifecycle = bundle.json(observation["lifecycleRef"])
        closure = gate._object(lifecycle["nativeRawFdClosure"], "closure")
        self.assertNotIn("environment", closure)
        self.assertNotIn(SECRET_MARKER.encode(), json.dumps(lifecycle).encode())
        for path, _checksum in bundle.files.values():
            self.assertNotIn(SECRET_MARKER.encode(), path.read_bytes())
        for kind in ("source", "environment", "worker", "native_schema", "native_projection", "native_environment"):
            with self.subTest(kind=kind):
                bundle, expected = self.legacy_bundle("bad-" + kind, kind)
                with self.assertRaises(ValueError):
                    evidence.read_retained_rss(bundle, expected)
