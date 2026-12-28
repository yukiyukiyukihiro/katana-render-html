from __future__ import annotations
from html_performance_memory_policy import (
    CURRENT_ACCEPTANCE_POLICY_VERSION, PREVIOUS_POLICY_VERSION, REASSESSMENT_POLICY_VERSIONS,
)
from html_performance_source_reuse_request import ReuseRequest
from html_performance_source_reuse_request import SCHEMA
from html_performance_source_reuse_request import create_request
from pathlib import Path
import argparse
import json
import sys

def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--measured-dir", required=True)
    parser.add_argument("--measured-manifest-sha256", required=True)
    parser.add_argument("--current-build-dir", required=True)
    parser.add_argument("--current-build-manifest-sha256", required=True)
    parser.add_argument("--current-build-artifact-path", required=True)
    parser.add_argument("--current-build-artifact-sha256", required=True)
    parser.add_argument("--request-output", type=Path, required=True)
    policy_group = parser.add_mutually_exclusive_group()
    for number in (3, 4, 5):
        version = f"html-memory-v{number}"
        policy_group.add_argument(f"--require-memory-policy-v{number}",
                                  action="store_const", const=version, dest="memory_policy_version")
    policy_group.add_argument("--require-current-memory-policy", action="store_const",
                              const=CURRENT_ACCEPTANCE_POLICY_VERSION, dest="memory_policy_version")
    args = parser.parse_args()
    request: ReuseRequest = {
        "schema": SCHEMA, "measuredDir": args.measured_dir,
        "measuredManifestSha256": args.measured_manifest_sha256,
        "currentBuildDir": args.current_build_dir,
        "currentBuildManifestSha256": args.current_build_manifest_sha256,
        "currentBuildArtifactPath": args.current_build_artifact_path,
        "currentBuildArtifactSha256": args.current_build_artifact_sha256,
    }
    try:
        result = create_request(request, args.request_output, args.repo,
                                memory_policy_version=args.memory_policy_version)
        print(json.dumps(result, sort_keys=True))
        return 0
    except (OSError, ValueError, KeyError) as error:
        print(f"HTML performance source reuse failed: {error}", file=sys.stderr)
        return 1
