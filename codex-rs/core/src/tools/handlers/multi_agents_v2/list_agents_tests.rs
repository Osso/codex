use super::*;
use pretty_assertions::assert_eq;
use serde_json::json;

#[test]
fn status_filter_matches_expected_agent_statuses() {
    let cases = [
        (json!("running"), AgentStatus::Running, true),
        (
            json!("completed"),
            AgentStatus::Completed(Some("done".to_string())),
            true,
        ),
        (
            json!("failed"),
            AgentStatus::Errored("failed".to_string()),
            true,
        ),
        (json!("non_final"), AgentStatus::PendingInit, true),
        (json!("non_final"), AgentStatus::Running, true),
        (json!("non_final"), AgentStatus::Interrupted, true),
        (json!("non_final"), AgentStatus::Completed(None), false),
        (json!("all"), AgentStatus::Shutdown, true),
    ];

    for (value, status, expected) in cases {
        let filter: StatusFilter = serde_json::from_value(value).expect("valid status filter");
        assert_eq!(filter.matches(&status), expected);
    }
}
