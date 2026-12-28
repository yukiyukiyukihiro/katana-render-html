from __future__ import annotations
import os
import subprocess
import tempfile
from pathlib import Path
import verify_html_performance_evidence as gate


def _schema_validate(root: Path, payload: bytes) -> None:
    program = ('import {parsePerformanceHistory} from "./scripts/html/performance-history.ts";'
               'parsePerformanceHistory(JSON.parse(await Bun.stdin.text()));')
    subprocess.run(["bun", "-e", program], cwd=root, input=payload, check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)


def _atomic_history_update(root: Path, history_path: Path, before: bytes, after: bytes, head: str) -> None:
    lock = history_path.with_name(history_path.name + ".promotion.lock")
    descriptor = os.open(lock, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    temporary: Path | None = None
    try:
        gate.require(not history_path.is_symlink() and history_path.read_bytes() == before
                     and gate.git(root, "rev-parse", "HEAD").strip() == head,
                     "history or HEAD changed during promotion")
        mode = history_path.stat().st_mode & 0o777
        with tempfile.NamedTemporaryFile(dir=history_path.parent, prefix=".history-promotion-",
                                         delete=False) as file:
            temporary = Path(file.name)
            os.fchmod(file.fileno(), mode)
            file.write(after)
            file.flush()
            os.fsync(file.fileno())
        gate.require(not history_path.is_symlink() and history_path.read_bytes() == before
                     and gate.git(root, "rev-parse", "HEAD").strip() == head,
                     "history or HEAD changed before replacement")
        os.replace(temporary, history_path)
        temporary = None
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)
        os.close(descriptor)
        lock.unlink()
