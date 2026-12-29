from __future__ import annotations
import hashlib
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import html_performance_reference as reference

from html_performance_reference_test_support import ReferenceTestFixtures, _write

class ActiveReferenceMemoryTest(ReferenceTestFixtures, unittest.TestCase):
    def test_v2_active_reference_accepts_memory_policy_and_rejects_invalid_boundaries(self) -> None:
        history = self.history()
        history["schema"] = "krr-html-performance-history-v2"
        history["activeReferenceSelectionNote"] = "selected by the recorded policy"
        records = history["records"]
        assert isinstance(records, list) and isinstance(records[0], dict)
        records[0]["memoryPolicy"] = self.memory_policy()
        legacy_record = dict(records[0])
        legacy_record["id"] = "legacy"
        legacy_record.pop("memoryPolicy")
        records.append(legacy_record)
        selected = reference.active_reference_at_commit(
            Path("/fixture"), "b" * 40, self.history_query(history),
        )
        self.assertIsNotNone(selected)
        self.assertEqual(selected.record_id if selected else None, "first")

        v1_history = self.history()
        v1_records = v1_history["records"]
        assert isinstance(v1_records, list) and isinstance(v1_records[0], dict)
        v1_records[0]["memoryPolicy"] = self.memory_policy()
        with self.assertRaisesRegex(ValueError, "v1 history cannot contain"):
            reference.active_reference_at_commit(
                Path("/fixture"), "b" * 40, self.history_query(v1_history),
            )

        invalid_policy_values: tuple[tuple[str, object], ...] = (
            ("version", "unsupported-memory-policy"),
            ("policySha256", "A" * 64),
            ("retentionEvidenceSha256", "bad"),
            ("candidateConditions", 83),
            ("acceptedConditions", 83),
            ("warmupCycles", 4),
            ("measuredCycles", 24),
        )
        for field, value in invalid_policy_values:
            with self.subTest(field=field):
                malformed = json.loads(json.dumps(history))
                malformed_records = malformed["records"]
                assert isinstance(malformed_records, list) and isinstance(malformed_records[0], dict)
                policy = malformed_records[0]["memoryPolicy"]
                assert isinstance(policy, dict)
                policy[field] = value
                with self.assertRaises(ValueError):
                    reference.active_reference_at_commit(
                        Path("/fixture"), "b" * 40, self.history_query(malformed),
                    )

        malformed = json.loads(json.dumps(history))
        malformed_records = malformed["records"]
        assert isinstance(malformed_records, list) and isinstance(malformed_records[0], dict)
        acceptance = malformed_records[0]["measuredAcceptance"]
        assert isinstance(acceptance, dict)
        acceptance["performanceNonregression"] = False
        with self.assertRaises(ValueError):
            reference.active_reference_at_commit(
                Path("/fixture"), "b" * 40, self.history_query(malformed),
            )

    def test_v3_active_reference_accepts_only_complete_memory_assessments(self) -> None:
        history = self.history()
        history["schema"] = "krr-html-performance-history-v2"
        history["activeReferenceSelectionNote"] = "existing active reference retained"
        rows = history["records"]
        assert isinstance(rows, list) and isinstance(rows[0], dict)
        rows[0]["memoryPolicy"] = self.memory_policy_v3()
        legacy = dict(rows[0])
        legacy["id"] = "legacy-v1"
        legacy.pop("memoryPolicy")
        rows.append(legacy)
        selected = reference.active_reference_at_commit(
            Path("/fixture"), "b" * 40, self.history_query(history),
        )
        self.assertEqual(selected.record_id if selected else None, "first")

        for field, value in (("candidateConditions", 83), ("acceptedConditions", 83),
                             ("warmupCycles", 4), ("measuredCycles", 24),
                             ("retentionEvidenceSha256", "bad")):
            with self.subTest(field=field):
                invalid = json.loads(json.dumps(history))
                records = invalid["records"]
                assert isinstance(records, list) and isinstance(records[0], dict)
                policy = records[0]["memoryPolicy"]
                assert isinstance(policy, dict)
                policy[field] = value
                with self.assertRaises(ValueError):
                    reference.active_reference_at_commit(
                        Path("/fixture"), "b" * 40, self.history_query(invalid),
                    )

        invalid_v1 = self.history()
        records = invalid_v1["records"]
        assert isinstance(records, list) and isinstance(records[0], dict)
        records[0]["memoryPolicy"] = self.memory_policy_v3()
        with self.assertRaisesRegex(ValueError, "v1 history cannot contain"):
            reference.active_reference_at_commit(
                Path("/fixture"), "b" * 40, self.history_query(invalid_v1),
            )

        unknown = json.loads(json.dumps(history))
        unknown["schema"] = "krr-html-performance-history-v3"
        with self.assertRaisesRegex(ValueError, "unsupported reference history"):
            reference.active_reference_at_commit(
                Path("/fixture"), "b" * 40, self.history_query(unknown),
            )

    def check_reference_accepts_mixed_legacy_history(self, version: str) -> None:
        history = self.history()
        history["schema"] = "krr-html-performance-history-v2"
        history["activeReferenceSelectionNote"] = "Retain legacy records"
        records = history["records"]
        assert isinstance(records, list) and isinstance(records[0], dict)
        records[0]["memoryPolicy"] = {**self.memory_policy_v4(), "version": version}
        legacy = dict(records[0])
        legacy["id"] = "legacy"
        legacy.pop("memoryPolicy")
        records.append(legacy)
        selected = reference.active_reference_at_commit(
            Path("/fixture"), "b" * 40, self.history_query(history),
        )
        self.assertEqual(selected.record_id if selected else None, "first")
        for field in ("candidateConditions", "acceptedConditions"):
            malformed = json.loads(json.dumps(history))
            malformed["records"][0]["memoryPolicy"][field] = 83
            with self.subTest(field=field), self.assertRaises(ValueError):
                reference.active_reference_at_commit(
                    Path("/fixture"), "b" * 40, self.history_query(malformed),
                )

    def test_reference_accepts_mixed_legacy_history_and_rejects_bad_counts(self) -> None:
        for version in ("html-memory-v4", "html-memory-v5", "html-memory-v6"):
            with self.subTest(version=version):
                self.check_reference_accepts_mixed_legacy_history(version)
