from __future__ import annotations
import stat
from pathlib import Path
import verify_html_performance_evidence as gate


def _check_legacy_runtime(bundle: gate.Bundle, expected: gate.JsonObject, context: gate.JsonObject,
                          execution: gate.JsonObject, worker: gate.JsonObject, worker_path: Path) -> None:
    gate.require(set(execution) == {"schema", "binaryIdentityBefore", "binaryIdentityAfter",
                    "actualEnvironmentSha256", "keyNames", "keyNamesSha256", "nonMetadataEnvironmentSha256",
                    "metadataKeys", "metadataValuesSha256"}
                 and execution.get("schema") == "krr-html-worker-runtime-execution-v1",
                 "legacy retention runtime execution differs")
    pair = gate.fixed_source_pair(expected)
    source = bundle.json(pair.get("before"))
    bundle.json(pair.get("end"))
    snapshot = gate._object(pair.get("snapshot"), "legacy retention snapshot")
    bundle.json(snapshot)
    root = Path(gate._text(source.get("root"), "legacy source root"))
    gate.require(root.is_absolute(), "legacy source root differs")
    before = gate._object(execution.get("binaryIdentityBefore"), "legacy binary before")
    after = gate._object(execution.get("binaryIdentityAfter"), "legacy binary after")
    gate.require(before == after and set(before) == {"path", "sha256", "size", "device", "inode", "mode", "mtimeNs", "ctimeNs"}
                 and before.get("path") == worker.get("path") and before.get("sha256") == worker.get("sha256")
                 and type(before.get("size")) is int and before.get("size") == worker_path.stat().st_size,
                 "legacy retention binary differs")
    mode = gate._integer(before.get("mode"), "legacy binary mode")
    gate.require(stat.S_ISREG(mode) and mode & 0o111 != 0, "legacy binary mode differs")
    for key in ("device", "inode"):
        gate.require(gate._integer(before.get(key), "legacy binary identity") >= 0, "legacy binary identity differs")
    for key in ("mtimeNs", "ctimeNs"):
        value = gate._text(before.get(key), "legacy binary timestamp")
        gate.require(value.isascii() and value.isdigit() and str(int(value)) == value,
                     "legacy binary timestamp differs")
    _check_legacy_environment(expected, context, execution, root, snapshot)


def _check_legacy_environment(expected: gate.JsonObject, context: gate.JsonObject,
                              execution: gate.JsonObject, root: Path, snapshot: gate.JsonObject) -> None:
    provenance = gate._object(expected.get("provenance"), "legacy retention provenance")
    endpoint = gate._object(gate._object(expected.get("endpointRefs"), "legacy endpoints").get("before"),
                            "legacy before endpoint")
    tool = gate._object(context.get("toolContext"), "legacy tool context")
    values: gate.JsonObject = {"KRR_PERF_RUSTC": provenance.get("rustc"),
        "KRR_PERF_CARGO": provenance.get("cargo"),
        "KRR_PERF_ENVIRONMENT_SHA256": endpoint.get("sha256"),
        "KRR_PERF_LOCK_PATH": str(root / gate.HARNESS_ROOT / "Cargo.lock"),
        "KRR_PERF_SOURCE_SNAPSHOT_PATH": snapshot.get("path")}
    gate.require(all(isinstance(value, str) and bool(value) for value in values.values()),
                 "legacy metadata values differ")
    gate.require(provenance.get("environment_sha256") == endpoint.get("sha256"),
                 "legacy measurement endpoint differs")
    gate.validate_worker_runtime_environment(
        execution, non_metadata_environment_sha=gate._text(tool.get("environmentSha256"), "legacy environment SHA"),
        metadata_values=values,
    )
