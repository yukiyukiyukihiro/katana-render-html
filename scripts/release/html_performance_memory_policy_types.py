"""Value types for HTML memory policy evaluation."""

from dataclasses import dataclass

from html_performance_paired_stats import PairedRegressionResult


@dataclass(frozen=True)
class PeakDelta:
    baseline: float
    candidate: float
    delta_bytes: float
    delta_ratio: float


@dataclass(frozen=True)
class PeakPhaseResult:
    version: str
    median: PeakDelta
    p95: PeakDelta
    maximum: PeakDelta
    time_regression: PairedRegressionResult
    speed_improvement: PairedRegressionResult
    median_speedup_ms: float
    median_speedup_ratio: float
    category: str
    peak_allowed: bool


@dataclass(frozen=True)
class Trend:
    tau: float | None
    p_value: float | None
    significant_upward: bool


@dataclass(frozen=True)
class RetentionResult:
    version: str
    trend_family_comparisons: int
    trend_family_alpha: float
    trend_alpha: float
    initial_median: float
    final_median: float
    delta_bytes: float
    budget_bytes: float
    overall_trend: Trend
    final_trend: Trend
    final_window_increase: bool
    retention_allowed: bool
