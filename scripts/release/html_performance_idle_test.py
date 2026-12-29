"""高負荷時に作業を譲るローカル計測の境界。"""
from __future__ import annotations

import os
import sys
import unittest
from contextlib import contextmanager
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock, patch

import html_production_cli as cli
import html_production_idle as idle
from html_production_interruption import BatchBudgetExhausted, WorkerHostLoadExhausted


class IdleProductionTest(unittest.TestCase):
    def setUp(self) -> None:
        self.enterContext(patch.dict(os.environ, GITHUB_ACTIONS="false"))
        self.head = self.enterContext(patch.object(idle.gate, "git", return_value="a" * 40))
        self.log: list[str] = []
        self.root = Path.cwd()
        self.enterContext(patch.object(idle, "candidate_build_locks", self.lock))
        self.enterContext(patch.object(idle.retained_runs, "managed_output", self.output))
        self.wait = self.enterContext(patch.object(
            idle, "wait_for_idle", side_effect=lambda: self.log.append("wait")))
        self.receipt = self.enterContext(patch.object(idle.gate, "read_json", return_value={
            "status": "closed", "formalAccepted": False, "policyAccepted": False,
            "head": "a" * 40, "conditionIds": ["first"], "completeConditionIds": ["first"],
        }))

    @contextmanager
    def lock(self, repo: Path):
        self.log.append("lock")
        try:
            yield
        finally:
            self.log.append("release")

    @contextmanager
    def output(self, repo: Path):
        yield repo / str(self.log.count("lock"))

    def test_only_busy_interruptions_restart_with_previous_receipt_after_unlocking(self) -> None:
        run = Mock(side_effect=[WorkerHostLoadExhausted("busy", busy=True), None])
        previous = self.root / "prior"
        idle.run_when_idle(self.root, previous, run)
        self.assertEqual(self.log, ["wait", "lock", "release"] * 2)
        self.assertEqual([c.args for c in run.call_args_list], [
            (self.root / "1", previous), (self.root / "2", self.root / "1")])
        self.receipt.assert_called_once_with(self.root / "1" / "batch-receipt.json")

    def test_empty_interruption_does_not_replace_previous_batch(self) -> None:
        self.receipt.return_value.update(conditionIds=[], completeConditionIds=[])
        for previous in (None, self.root / "prior"):
            with self.subTest(previous=previous):
                run = Mock(side_effect=[WorkerHostLoadExhausted("busy", busy=True), None])
                idle.run_when_idle(self.root, previous, run)
                self.assertEqual([c.args[1] for c in run.call_args_list], [previous, previous])

    def test_partial_samples_are_resumed_even_before_the_first_condition_completes(self) -> None:
        self.receipt.return_value.update(conditionIds=[], completeConditionIds=[],
                                         partialConditionRef={"path": "partial", "sha256": "b" * 64})
        run = Mock(side_effect=[WorkerHostLoadExhausted("busy", busy=True), None])
        idle.run_when_idle(self.root, None, run)
        self.assertEqual(run.call_args_list[-1].args[1], self.root / "1")

    def test_unclosed_or_accepted_receipts_are_not_retried(self) -> None:
        valid = self.receipt.return_value
        for key, value in (("status", "open"), ("formalAccepted", True), ("policyAccepted", True),
                           ("head", "b" * 40), ("conditionIds", None), ("completeConditionIds", [])):
            with self.subTest(key=key):
                self.receipt.return_value = valid.copy()
                self.receipt.return_value[key] = value
                run = Mock(side_effect=WorkerHostLoadExhausted("busy", busy=True))
                with self.assertRaises(WorkerHostLoadExhausted):
                    idle.run_when_idle(self.root, None, run)
                run.assert_called_once()

    def test_unavailable_observation_or_other_failures_never_restart(self) -> None:
        for exception in (WorkerHostLoadExhausted("unavailable"), BatchBudgetExhausted(),
                          ValueError("source"), KeyboardInterrupt()):
            with self.subTest(error=type(exception)), self.assertRaises(type(exception)):
                idle.run_when_idle(self.root, None, Mock(side_effect=exception))
        self.receipt.assert_not_called()

    def test_change_during_wait_requires_new_invocation(self) -> None:
        self.head.side_effect = ["a" * 40, "b" * 40]
        run = Mock()
        with self.assertRaisesRegex(ValueError, "source changed"):
            idle.run_when_idle(self.root, None, run)
        run.assert_not_called()

    def test_cli_preserves_full_catalog_and_uses_only_new_capacity_binding(self) -> None:
        args = ["produce", "--when-idle", "--fixed-reference", "--catalog-plan", "plan",
                "--interaction-report", "interaction", "--resume-batch", "prior"]
        with (patch.object(sys, "argv", args), patch.object(cli, "produce") as produce,
              patch("initialize_ci_capacity_state.write_html_performance_binding", return_value="hash")):
            cli.main()
        produce.assert_called_once_with(
            self.root, self.root / "1", self.root / "capacity/binding.json", "hash",
            self.root / "plan", fixed_reference=True, resume_batch=self.root / "prior")

    def test_cli_does_not_extend_scheduling_to_ci_or_diagnostics(self) -> None:
        args = ["produce", "--when-idle", "--catalog-plan", "plan", "--interaction-report", "input"]
        for more in ([], ["--fixed-reference", "--max-conditions", "2"],
                     ["--fixed-reference", "--diagnostic-only"]):
            with patch.object(sys, "argv", args + more), self.assertRaises(SystemExit):
                cli.main()
        with patch.dict(os.environ, GITHUB_ACTIONS="true"), self.assertRaisesRegex(ValueError, "local"):
            idle.run_when_idle(self.root, None, Mock())
        self.wait.assert_not_called()


class IdleLoadTest(unittest.TestCase):
    def test_noise_resets_the_quiet_period(self) -> None:
        samples = [SimpleNamespace(before=v) for v in (0.1, 0.2, 0.31, 0.2, 0.2, 0.19)]
        with (patch.object(idle.host_load, "start", side_effect=samples) as start,
              patch.object(idle.time, "sleep") as sleep):
            idle.wait_for_idle()
        self.assertEqual(start.call_count, 6)
        sleep.assert_called_once_with(5)
