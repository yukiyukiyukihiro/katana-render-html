from __future__ import annotations
import hashlib
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import html_performance_reference as reference

class ReferenceTestFixtures:
    def history(self, active: str = "first") -> dict[str, object]:
        record = {
            "id": "first", "sourceCommit": "1" * 40, "bundleManifestSha256": "2" * 64,
            "evidence": {"verifierStdoutSha256": "3" * 64},
            "scope": {"candidateConditions": 84},
            "measuredAcceptance": {"verifierExitCode": 0, "performanceNonregression": True,
                                   "outputFontIdentityEquivalence": "established",
                                   "htmlMinimumScore": 92, "htmlScoreThreshold": 90},
            "candidatePhaseStatistics": {name: {"maxSampleSeconds": 1.0} for name in (
                "cold_open", "warm_open", "re_display", "full_y", "post_operation", "same_session_resize")},
            "referenceBuild": {"schema": "krr-html-performance-reference-build-pins-v1",
                               "buildArtifactSchema": "krr-html-performance-build-artifact-v3",
                               **{field: "4" * 64 for field in reference.REFERENCE_BUILD_FIELDS}},
        }
        return {"schema": "krr-html-performance-history-v1", "activeReferenceRecordId": active,
                "records": [record]}

    @staticmethod
    def memory_policy(**overrides: object) -> dict[str, object]:
        return {
            "version": "html-memory-v2", "policySha256": "a" * 64,
            "retentionEvidenceSha256": "b" * 64, "candidateConditions": 84,
            "acceptedConditions": 84, "warmupCycles": 5, "measuredCycles": 25,
            **overrides,
        }

    @staticmethod
    def memory_policy_v3(**overrides: object) -> dict[str, object]:
        return {
            "version": "html-memory-v3", "policySha256": "a" * 64,
            "retentionEvidenceSha256": "b" * 64, "candidateConditions": 84,
            "acceptedConditions": 84, "warmupCycles": 5, "measuredCycles": 25,
            **overrides,
        }

    @staticmethod
    def memory_policy_v4(**overrides: object) -> dict[str, object]:
        return {
            "version": "html-memory-v4", "policySha256": "c" * 64,
            "retentionEvidenceSha256": "d" * 64, "candidateConditions": 84,
            "acceptedConditions": 84, "warmupCycles": 5, "measuredCycles": 25,
            **overrides,
        }

    def history_query(self, value: dict[str, object]) -> reference.GitQuery:
        def query(_root: Path, args: tuple[str, ...]) -> str:
            return reference.HISTORY_PATH if args[0] == "ls-tree" else json.dumps(value)
        return query


def _write(path: Path, value: object) -> dict[str, str]:
    path.write_text(json.dumps(value, sort_keys=True), encoding="utf8")
    return {"path": str(path), "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}
