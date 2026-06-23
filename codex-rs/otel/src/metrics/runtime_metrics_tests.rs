use super::RuntimeMetricsSummary;

#[test]
fn runtime_metrics_summary_is_not_empty_when_only_timing_fields_are_set() {
    assert!(RuntimeMetricsSummary::default().is_empty());

    let summary = RuntimeMetricsSummary {
        turn_ttft_ms: 42,
        ..RuntimeMetricsSummary::default()
    };

    assert!(!summary.is_empty());
}
