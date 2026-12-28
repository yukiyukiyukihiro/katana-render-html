from __future__ import annotations
from html_performance_source_reuse_request import (
    SCHEMA,
    ELIGIBILITY_SCHEMA,
    ARTIFACT_REUSE_KINDS,
    ReuseRequest,
    _directory,
    _sha,
    _request,
    _new_git_query,
    _validate,
    _request_path,
    _stamp,
    _eligibility_matches,
    verify_reuse_request,
    create_request,
)
from html_performance_source_reuse_cli_entrypoint import (
    main,
)

if __name__ == "__main__":
    main()
