from __future__ import annotations
import json
import html_performance_memory_evidence as evidence
import html_performance_memory_policy as policy
import verify_html_performance_evidence as gate
from html_performance_memory_evidence_fixture import Fixture


class CandidateEvidenceTest(Fixture):
    def test_candidate_only_never_accepts_an_absent_baseline(self) -> None:
        candidates = self.candidate_fixture()
        result = evidence.evaluate_candidate_only(candidates, self.expected, self.retained)
        self.assertTrue(result["candidateRetentionPass"])
        self.assertFalse(result["policyPass"])
        self.assertFalse(result["formalAccepted"])
        self.assertEqual(result["candidateSamples"], 25)
        legacy = evidence.evaluate_candidate_only(candidates, self.expected, self.retained,
                                                   policy_version=policy.LEGACY_POLICY_VERSION)
        self.assertEqual(legacy["version"], policy.LEGACY_POLICY_VERSION)
        self.assertFalse(legacy["formalAccepted"])
        with self.assertRaisesRegex(ValueError, "unsupported memory policy version"):
            evidence.evaluate_candidate_only(candidates, self.expected, self.retained,
                                             policy_version="unknown")
        with self.assertRaises(ValueError):
            evidence.evaluate_candidate_only(candidates[:-1], self.expected, self.retained)
        with self.assertRaises(ValueError):
            evidence.evaluate_candidate_only(candidates[:4] + candidates[:1], self.expected, self.retained)

    def test_candidate_only_checks_known_condition_and_real_report_metadata(self) -> None:
        candidates = self.candidate_fixture()
        catalog = gate._object(self.expected["catalogCondition"], "catalog")
        catalog["condition_id"] = "unknown"
        with self.assertRaises(ValueError):
            evidence.evaluate_candidate_only(candidates, self.expected, self.retained)
        catalog["condition_id"] = "navigation/top/1280x900@1"
        report = gate.read_json(candidates[0])
        report["measurement_executed"] = False
        candidates[0].write_text(json.dumps(report))
        with self.assertRaises(ValueError):
            evidence.evaluate_candidate_only(candidates, self.expected, self.retained)
