from __future__ import annotations
from html_performance_source_reuse_contract import (
    ALLOWED,
    GitBytes,
    GitText,
    PUBLICATION_MEASURED_HEAD,
    PUBLICATION_OLD_REUSE_MODULE_SHA,
    PUBLICATION_REUSE_MODULE,
    PUBLICATION_REUSE_TEST,
    PUBLICATION_SOURCE_HASHES,
    PUBLICATION_WORKFLOW,
    RELEASE_ONLY_PROGRAMS,
    Records,
    TEST_ANCHOR_SHA,
    TEST_LOGGER,
    TEST_PARENT,
    TEST_PARENT_SHA,
    TEST_PATHS,
    TEST_ROOT,
    VALIDATION_COHORT_ADDITIONS,
    ZERO_SCROLL_MEASURED_HEAD,
    ZERO_SCROLL_REVIEWED_FILES,
    ZERO_SCROLL_SELF,
    _publication_gate_changes,
    _zero_scroll_policy_changes,
    is_zero_scroll_transition_program,
)
from html_performance_source_reuse_cohort_data import (
    FROZEN_RELEASE_MEASURED_HEAD,
    FROZEN_RELEASE_PREFLIGHT_CHANGES,
    FROZEN_RELEASE_TARGET_GATE,
    VALIDATION_COHORT_CHANGES,
)
from html_performance_source_reuse_validation import (
    FROZEN_RELEASE_CI_CHANGES,
)
from html_performance_source_reuse_cohort_changes import (
    cache_only_collector_change,
    equivalent_program_records,
    frozen_release_ci_change,
    validation_cohort_change,
)
from html_performance_source_reuse_reassessment import (
    V3_REASSESSMENT_PROGRAM_PAIRS,
    V3_REASSESSMENT_SELF_PREDECESSORS,
    V4_REASSESSMENT_PROGRAM_PAIRS,
    _reassessment_producer_ast_matches,
    v3_reassessment_program_change,
    v4_reassessment_program_change,
)
from html_performance_source_reuse_authentication import (
    known_auth_program_change,
)
from html_performance_source_reuse_binary_review import (
    SAME_BINARY_REVIEWED_ADDITIONS,
    SAME_BINARY_REVIEWED_BASE,
    SELF_MODULE_CANONICAL_SHA256,
    SourceReuseContext,
    _SAME_BINARY_REVIEWED_FILES,
    reviewed_same_binary_migration,
    reviewed_same_binary_self,
    reviewed_svg_provenance_change,
)
from html_performance_source_reuse_review_modes import (
    _modes,
    _release_manifest_pin_source,
    _reviewed_frozen_release_programs,
    _reviewed_parse5_cohort,
)
from html_performance_source_reuse_change_checker import (
    _specific_source_changes,
)
from html_performance_source_reuse_loader import (
    validate_reuse_source,
)
