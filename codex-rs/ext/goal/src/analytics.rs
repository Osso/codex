use codex_analytics::AnalyticsEventsClient;

/// Goal analytics egress was removed in the fork. The handle and its methods are
/// retained as no-ops so the goal runtime keeps compiling and calling them.
#[derive(Clone)]
pub(crate) struct GoalAnalytics {
    #[allow(dead_code)]
    client: AnalyticsEventsClient,
}

pub(crate) enum GoalEventAttribution<'a> {
    Turn(&'a str),
    NoTurn,
}

impl GoalAnalytics {
    pub(crate) fn new(client: AnalyticsEventsClient) -> Self {
        Self { client }
    }

    pub(crate) fn created(
        &self,
        _goal: &codex_state::ThreadGoal,
        _attribution: GoalEventAttribution<'_>,
    ) {
    }

    pub(crate) fn usage_accounted(
        &self,
        _goal: &codex_state::ThreadGoal,
        _attribution: GoalEventAttribution<'_>,
    ) {
    }

    pub(crate) fn status_changed(
        &self,
        _goal: &codex_state::ThreadGoal,
        _previous_status: Option<codex_state::ThreadGoalStatus>,
        _attribution: GoalEventAttribution<'_>,
    ) {
    }

    pub(crate) fn cleared(&self, _goal: &codex_state::ThreadGoal) {}
}
