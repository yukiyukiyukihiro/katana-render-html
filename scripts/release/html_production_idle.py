"""ローカルの全件計測に限り、CPU負荷で中断した確定済みバッチを引き継ぐ。"""
from __future__ import annotations

import os
import sys
import time
from collections.abc import Callable
from pathlib import Path

import html_performance_host_load as host_load
import html_performance_retained_runs as retained_runs
import verify_html_performance_evidence as gate
from html_production_interruption import WorkerHostLoadExhausted
from html_production_locks import candidate_build_locks
from html_production_quiet_window import _RETRY_CONFIRM_ABOVE


def wait_for_idle() -> None:
    quiet = 0
    while quiet < 3:
        probe = host_load.start()
        if probe.before <= _RETRY_CONFIRM_ABOVE:
            quiet += 1
            continue
        quiet = 0
        time.sleep(5)


def run_when_idle(repo: Path, resume: Path | None, run: Callable[[Path, Path | None], None]) -> None:
    if os.environ.get("GITHUB_ACTIONS") == "true":
        raise ValueError("idle scheduling is local only")
    head = gate.git(repo, "rev-parse", "HEAD").strip()
    while True:
        # 待機中は次の出力先を作らず、ビルドや検証のロックを取得しない。
        print("Waiting for low CPU load before HTML measurement.", file=sys.stderr, flush=True)
        wait_for_idle()
        with candidate_build_locks(repo), retained_runs.managed_output(repo) as destination:
            gate.require(gate.git(repo, "rev-parse", "HEAD").strip() == head,
                         "HTML measurement source changed while waiting")
            try:
                run(destination, resume)
            except WorkerHostLoadExhausted as error:
                if not error.busy:
                    raise
                # 次の採取は通常の --resume-batch と同じ全検証を通す。再開不可なら失敗させる。
                receipt = gate.read_json(destination / "batch-receipt.json")
                ids = receipt.get("conditionIds")
                if (receipt.get("head") != head or receipt.get("status") != "closed"
                        or not isinstance(ids, list) or ids != receipt.get("completeConditionIds")
                        or receipt.get("formalAccepted") is not False
                        or receipt.get("policyAccepted") is not False):
                    raise
                # 完了も部分試行もない出力は保存されないため、従来の再開元を維持する。
                if ids or "partialConditionRef" in receipt:
                    resume = destination
                print("CPU busy. Waiting for the next quiet period.", file=sys.stderr, flush=True)
            else:
                return
