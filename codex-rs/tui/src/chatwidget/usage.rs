use codex_app_server_protocol::ConsumeAccountRateLimitResetCreditOutcome;
use codex_app_server_protocol::ConsumeAccountRateLimitResetCreditResponse;
use codex_app_server_protocol::RateLimitResetCreditsSummary;
use uuid::Uuid;

use super::*;

const USAGE_MENU_VIEW_ID: &str = "usage-menu";
const RATE_LIMIT_RESET_VIEW_ID: &str = "rate-limit-reset";

impl ChatWidget {
    pub(super) fn open_usage_menu(&mut self) {
        let reset_eligible =
            self.has_chatgpt_account && !self.plan_type.is_some_and(PlanType::is_workspace_account);
        let (reset_action_enabled, reset_description) =
            match (reset_eligible, self.available_rate_limit_reset_credits) {
                (true, Some(available_count)) if available_count > 0 => (
                    true,
                    format!(
                        "You have {available_count} {} available.",
                        reset_label(available_count)
                    ),
                ),
                (true, _) => (true, "Check reset availability.".to_string()),
                (false, _) => (false, "No rate-limit resets available.".to_string()),
            };
        self.bottom_pane.show_selection_view(SelectionViewParams {
            view_id: Some(USAGE_MENU_VIEW_ID),
            title: Some("Usage".to_string()),
            subtitle: Some("Redeem an earned rate-limit reset.".to_string()),
            footer_hint: Some(standard_popup_hint_line()),
            items: vec![SelectionItem {
                name: "Redeem rate-limit reset".to_string(),
                description: Some(reset_description),
                is_disabled: !reset_action_enabled,
                actions: vec![Box::new(|tx| {
                    tx.send(AppEvent::OpenRateLimitResetCredits);
                })],
                dismiss_on_select: true,
                ..Default::default()
            }],
            ..Default::default()
        });
    }

    pub(crate) fn show_rate_limit_reset_loading_popup(&mut self) {
        self.pending_rate_limit_reset_request_id = None;
        self.bottom_pane.show_selection_view(SelectionViewParams {
            view_id: Some(RATE_LIMIT_RESET_VIEW_ID),
            title: Some("Rate-limit resets".to_string()),
            subtitle: Some("Checking reset availability...".to_string()),
            items: vec![SelectionItem {
                name: "Checking...".to_string(),
                is_disabled: true,
                ..Default::default()
            }],
            ..Default::default()
        });
    }

    pub(crate) fn finish_rate_limit_reset_credits_loaded(
        &mut self,
        result: Result<RateLimitResetCreditsSummary, String>,
    ) {
        let params = match result {
            Ok(summary) => {
                self.available_rate_limit_reset_credits = Some(summary.available_count);
                if summary.available_count > 0 {
                    Self::rate_limit_reset_confirm_params(summary.available_count)
                } else {
                    Self::rate_limit_reset_message_params("No rate-limit resets are available.")
                }
            }
            Err(_) => SelectionViewParams {
                view_id: Some(RATE_LIMIT_RESET_VIEW_ID),
                title: Some("Rate-limit resets".to_string()),
                subtitle: Some("Couldn't check reset availability. Please try again.".to_string()),
                items: vec![
                    SelectionItem {
                        name: "Try again".to_string(),
                        actions: vec![Box::new(|tx| {
                            tx.send(AppEvent::OpenRateLimitResetCredits);
                        })],
                        dismiss_on_select: true,
                        ..Default::default()
                    },
                    SelectionItem {
                        name: "Close".to_string(),
                        dismiss_on_select: true,
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
        };
        self.replace_active_rate_limit_reset_popup(params);
    }

    pub(crate) fn show_rate_limit_reset_consuming_popup(&mut self) -> u64 {
        let request_id = self.take_next_rate_limit_reset_request_id();
        self.pending_rate_limit_reset_request_id = Some(request_id);
        self.show_or_replace_rate_limit_reset_popup(SelectionViewParams {
            view_id: Some(RATE_LIMIT_RESET_VIEW_ID),
            title: Some("Rate-limit resets".to_string()),
            subtitle: Some("Resetting usage...".to_string()),
            items: vec![SelectionItem {
                name: "Resetting...".to_string(),
                is_disabled: true,
                ..Default::default()
            }],
            ..Default::default()
        });
        request_id
    }

    pub(crate) fn finish_rate_limit_reset_consume(
        &mut self,
        request_id: u64,
        idempotency_key: String,
        result: Result<ConsumeAccountRateLimitResetCreditResponse, String>,
    ) -> bool {
        if self.pending_rate_limit_reset_request_id != Some(request_id) {
            return false;
        }
        self.pending_rate_limit_reset_request_id = None;

        match result {
            Ok(response) => {
                let message = match response.outcome {
                    ConsumeAccountRateLimitResetCreditOutcome::Reset => {
                        if let Some(available_count) = self.available_rate_limit_reset_credits {
                            self.available_rate_limit_reset_credits =
                                Some(available_count.saturating_sub(1));
                        }
                        "Usage reset."
                    }
                    ConsumeAccountRateLimitResetCreditOutcome::NothingToReset => {
                        "Your usage does not need a reset right now."
                    }
                    ConsumeAccountRateLimitResetCreditOutcome::NoCredit => {
                        self.available_rate_limit_reset_credits = Some(0);
                        "No rate-limit resets are available."
                    }
                    ConsumeAccountRateLimitResetCreditOutcome::AlreadyRedeemed => "Usage reset.",
                };
                self.replace_active_rate_limit_reset_popup(Self::rate_limit_reset_message_params(
                    message,
                ));
                matches!(
                    response.outcome,
                    ConsumeAccountRateLimitResetCreditOutcome::Reset
                        | ConsumeAccountRateLimitResetCreditOutcome::AlreadyRedeemed
                )
            }
            Err(_) => {
                self.replace_active_rate_limit_reset_popup(SelectionViewParams {
                    view_id: Some(RATE_LIMIT_RESET_VIEW_ID),
                    title: Some("Rate-limit resets".to_string()),
                    subtitle: Some("Couldn't reset usage. Please try again.".to_string()),
                    items: vec![
                        SelectionItem {
                            name: "Try again".to_string(),
                            actions: vec![Box::new(move |tx| {
                                tx.send(AppEvent::ConsumeRateLimitResetCredit {
                                    idempotency_key: idempotency_key.clone(),
                                });
                            })],
                            dismiss_on_select: true,
                            ..Default::default()
                        },
                        SelectionItem {
                            name: "Close".to_string(),
                            dismiss_on_select: true,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                });
                false
            }
        }
    }

    pub(crate) fn update_rate_limit_reset_credits(
        &mut self,
        summary: Option<RateLimitResetCreditsSummary>,
    ) {
        if let Some(summary) = summary {
            self.available_rate_limit_reset_credits = Some(summary.available_count);
        }
    }

    fn rate_limit_reset_confirm_params(available_count: i64) -> SelectionViewParams {
        let idempotency_key = Uuid::new_v4().to_string();
        SelectionViewParams {
            view_id: Some(RATE_LIMIT_RESET_VIEW_ID),
            title: Some("Rate-limit resets".to_string()),
            subtitle: Some(format!(
                "You have {available_count} {} available.",
                reset_label(available_count)
            )),
            items: vec![
                SelectionItem {
                    name: "Use one reset".to_string(),
                    actions: vec![Box::new(move |tx| {
                        tx.send(AppEvent::ConsumeRateLimitResetCredit {
                            idempotency_key: idempotency_key.clone(),
                        });
                    })],
                    dismiss_on_select: false,
                    ..Default::default()
                },
                SelectionItem {
                    name: "Close".to_string(),
                    dismiss_on_select: true,
                    ..Default::default()
                },
            ],
            ..Default::default()
        }
    }

    fn rate_limit_reset_message_params(message: &str) -> SelectionViewParams {
        SelectionViewParams {
            view_id: Some(RATE_LIMIT_RESET_VIEW_ID),
            title: Some("Rate-limit resets".to_string()),
            subtitle: Some(message.to_string()),
            items: vec![SelectionItem {
                name: "Close".to_string(),
                dismiss_on_select: true,
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    fn replace_active_rate_limit_reset_popup(&mut self, params: SelectionViewParams) {
        if self.bottom_pane.active_view_id() != Some(RATE_LIMIT_RESET_VIEW_ID) {
            return;
        }
        self.bottom_pane
            .replace_selection_view_if_active(RATE_LIMIT_RESET_VIEW_ID, params);
        self.request_redraw();
    }

    fn show_or_replace_rate_limit_reset_popup(&mut self, params: SelectionViewParams) {
        if self.bottom_pane.active_view_id() == Some(RATE_LIMIT_RESET_VIEW_ID) {
            self.bottom_pane
                .replace_selection_view_if_active(RATE_LIMIT_RESET_VIEW_ID, params);
            self.request_redraw();
        } else {
            self.bottom_pane.show_selection_view(params);
        }
    }

    fn take_next_rate_limit_reset_request_id(&mut self) -> u64 {
        let request_id = self.next_rate_limit_reset_request_id;
        self.next_rate_limit_reset_request_id = self
            .next_rate_limit_reset_request_id
            .wrapping_add(/*rhs*/ 1);
        request_id
    }
}

fn reset_label(count: i64) -> &'static str {
    if count == 1 {
        "rate-limit reset"
    } else {
        "rate-limit resets"
    }
}
