use super::AgentControl;
use super::last_task_message_from_communication;
use codex_protocol::ThreadId;
use codex_protocol::error::Result as CodexResult;
use codex_protocol::protocol::InterAgentCommunication;
use codex_protocol::protocol::Op;

impl AgentControl {
    pub(crate) async fn send_inter_agent_communication(
        &self,
        agent_id: ThreadId,
        communication: InterAgentCommunication,
    ) -> CodexResult<String> {
        let last_task_message = last_task_message_from_communication(&communication);
        let state = self.upgrade()?;
        if communication.trigger_turn
            && state
                .get_thread(agent_id)
                .await?
                .codex
                .session
                .active_turn
                .lock()
                .await
                .is_some()
        {
            self.interrupt_agent(agent_id).await?;
        }
        let op = Op::InterAgentCommunication { communication };
        self.ensure_execution_capacity_for_op(agent_id, &op).await?;
        let result = self
            .handle_thread_request_result(agent_id, &state, state.send_op(agent_id, op).await)
            .await;
        if result.is_ok() {
            match last_task_message {
                Some(last_task_message) => self
                    .state
                    .update_last_task_message(agent_id, last_task_message),
                None => self.state.clear_last_task_message(agent_id),
            }
        }
        result
    }

    /// Interrupt the current task for an existing agent thread.
    pub(crate) async fn interrupt_agent(&self, agent_id: ThreadId) -> CodexResult<String> {
        let state = self.upgrade()?;
        self.handle_thread_request_result(
            agent_id,
            &state,
            state.send_op(agent_id, Op::Interrupt).await,
        )
        .await
    }
}
