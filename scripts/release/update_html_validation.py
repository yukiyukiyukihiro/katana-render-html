"""Keep HTML validation workflow pins on the package revision."""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

_OWNER = b"yukiyukiyukihiro/katana-render-validation"
_ACTIONS = {
    "html-native.yml": _OWNER + b"/.github/actions/macos-proof",
    "publish-crates.yml": _OWNER + b"/.github/actions/publish-crates",
}
_PACKAGE_PREFIX = b"github:" + _OWNER + b"#"
_SHA = re.compile(r"[0-9a-f]{40}\Z")


def _json_object(pairs: list[tuple[str, object]]) -> dict[str, object]:
    result: dict[str, object] = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate package key: {key}")
        result[key] = value
    return result


def _validate_package(package: bytes, revision: str) -> None:
    expected = _PACKAGE_PREFIX.decode() + revision
    if package.count(_PACKAGE_PREFIX) != 1:
        raise ValueError("package has ambiguous validation dependency references")
    try:
        data = json.loads(package.decode("utf-8"), object_pairs_hook=_json_object)
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise ValueError("package.json is not valid JSON") from exc
    if not isinstance(data, dict):
        raise ValueError("package.json must be an object")
    dependencies = data.get("devDependencies")
    if not isinstance(dependencies, dict) or dependencies.get("katana-render-validation") != expected:
        raise ValueError("katana-render-validation must point to the requested revision")


def _align_one(workflow: bytes, action: bytes, revision: str) -> bytes:
    if _SHA.fullmatch(revision) is None:
        raise ValueError("revision must be a 40-character lowercase SHA")
    if workflow.count(action) != 1:
        raise ValueError("workflow has ambiguous validation action references")
    prefix = rb"- id: local\r?\n[ \t]+continue-on-error: true\r?\n[ \t]+uses: " if action == _ACTIONS["html-native.yml"] else rb"- uses: "
    pattern = re.compile(
        rb"(?m)^([ \t]*" + prefix + re.escape(action) + rb"@)([0-9a-f]{40})([ \t]*)(\r?\n|$)"
    )
    matches = list(pattern.finditer(workflow))
    if len(matches) != 1:
        raise ValueError("workflow must contain one exact standalone validation action")
    match = matches[0]
    return workflow[:match.start(2)] + revision.encode("ascii") + workflow[match.end(2):]


def align_action(workflow: bytes, package: bytes, revision: str) -> bytes:
    """Return one workflow with its owned action pin aligned to ``revision``."""
    if _SHA.fullmatch(revision) is None:
        raise ValueError("revision must be a 40-character lowercase SHA")
    _validate_package(package, revision)
    actions = [action for action in _ACTIONS.values() if action in workflow]
    if len(actions) != 1:
        raise ValueError("workflow must contain one known validation action")
    return _align_one(workflow, actions[0], revision)


def update(root: Path, revision: str) -> None:
    """Synchronize the two fixed HTML release files without following symlinks."""
    root = root.resolve(strict=True)
    workflow_paths = [root / ".github/workflows" / name for name in _ACTIONS]
    package_path = root / "package.json"
    paths = (*workflow_paths, package_path)
    if any(path.is_symlink() or path.resolve() != path for path in paths):
        raise ValueError("fixed update paths must not be symlinks")
    package = package_path.read_bytes()
    workflows = {path: path.read_bytes() for path in workflow_paths}
    _validate_package(package, revision)
    updated = {}
    for path, value in workflows.items():
        expected = _ACTIONS[path.name]
        if any(other in value for other in _ACTIONS.values() if other != expected):
            raise ValueError("unexpected validation action in workflow")
        updated[path] = _align_one(value, expected, revision)
    for path, value in updated.items():
        if value != workflows[path]:
            if path.is_symlink() or path.resolve() != path:
                raise ValueError("workflow path became a symlink")
            path.write_bytes(value)


def main(argv: list[str] | None = None) -> None:
    args = sys.argv[1:] if argv is None else argv
    if len(args) != 1 or _SHA.fullmatch(args[0]) is None:
        raise ValueError("usage: update_html_validation.py <40-char-lowercase-sha>")
    update(Path(__file__).resolve().parents[2], args[0])


if __name__ == "__main__":
    main()
