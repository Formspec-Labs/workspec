// Rust guideline compliant 2026-02-21

//! Durable runtime command contracts.
//!
//! This module exposes the storage- and backend-neutral command surface for a
//! WOS runtime. Concrete adapters can implement the trait directly, while the
//! current `WosRuntime` remains the reference in-memory adapter.

use serde::{Deserialize, Serialize};
use wos_core::ProvenanceRecord;
use wos_core::agent::{AgentResult, AgentTask};
use wos_core::instance::{PendingEvent, WorkflowProcess};

use crate::intake::{IntakeAcceptanceDecision, IntakeAcceptanceRequest};
use crate::runtime::{
    CreateProcessRequest, DismissTaskResult, DrainOnceResult, PersistDraftResult, RuntimeError,
    TaskSubmissionResult,
};
use wos_events::custody::{CustodyAppendContext, CustodyAppendInput, CustodyAppendReceipt};

/// Cause of a custody outage that the durable owner can retry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AppendRetryReason {
    Timeout,
    DependencyUnavailable,
    MalformedAcknowledgment,
}

/// Cause of a permanent custody refusal for the same input and authority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AppendTerminalReason {
    InvalidRecord,
    AppendRefused,
    HashConflict,
    InvalidAcknowledgment,
}

/// ADR 0070 custody append failure. The durable owner owns retry timing and budget.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AppendFailure {
    #[error("custody append can be retried ({reason:?}): {detail}")]
    Retryable {
        reason: AppendRetryReason,
        detail: String,
    },
    #[error(
        "custody append budget exhausted ({reason:?}) after {total_attempts} attempts over {total_elapsed_ms}ms: {detail}"
    )]
    BudgetExhausted {
        reason: AppendRetryReason,
        detail: String,
        total_attempts: u32,
        total_elapsed_ms: u64,
    },
    #[error("custody append refused ({reason:?}): {detail}")]
    Terminal {
        reason: AppendTerminalReason,
        detail: String,
    },
}

impl AppendFailure {
    #[must_use]
    pub const fn is_retryable(&self) -> bool {
        matches!(self, Self::Retryable { .. })
    }

    #[must_use]
    pub const fn is_budget_exhausted(&self) -> bool {
        matches!(self, Self::BudgetExhausted { .. })
    }

    /// Records the durable owner's observed attempt. Only that owner supplies the
    /// attempt number and remaining budget.
    #[must_use]
    pub fn to_commit_attempt_failure(
        &self,
        minter: &stack_common_typeid::TypeIdMinter,
        target_event_hash: &str,
        attempt_count: u32,
        retry_budget_remaining_ms: u64,
    ) -> ProvenanceRecord {
        use wos_core::{CommitAttemptFailureInput, CommitFailureKind};
        let retry_kind = |reason| match reason {
            AppendRetryReason::Timeout => CommitFailureKind::NetworkTimeout,
            AppendRetryReason::DependencyUnavailable => CommitFailureKind::SubstrateDown,
            AppendRetryReason::MalformedAcknowledgment => CommitFailureKind::Other,
        };
        let (failure_kind, attempt_count, budget, payload) = match self {
            Self::Retryable { reason, .. } => (
                retry_kind(*reason),
                attempt_count,
                retry_budget_remaining_ms,
                serde_json::json!({"class": "retryable", "reason": reason}),
            ),
            Self::BudgetExhausted {
                reason,
                total_attempts,
                total_elapsed_ms,
                ..
            } => (
                retry_kind(*reason),
                *total_attempts,
                0,
                serde_json::json!({"class": "budgetExhausted", "reason": reason, "totalElapsedMs": total_elapsed_ms}),
            ),
            Self::Terminal { reason, .. } => (
                if *reason == AppendTerminalReason::HashConflict {
                    CommitFailureKind::HashConflict
                } else {
                    CommitFailureKind::Other
                },
                attempt_count,
                0,
                serde_json::json!({"class": "terminal", "reason": reason}),
            ),
        };
        ProvenanceRecord::commit_attempt_failure(
            minter,
            CommitAttemptFailureInput {
                target_event_hash,
                failure_kind,
                attempt_count,
                retry_budget_remaining_ms: budget,
                error_payload: Some(payload),
                context: None,
            },
        )
    }
}

/// Decision and outcome from an agent capability invocation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentInvocationDecision {
    /// True when preconditions or policy blocked invocation.
    pub invocation_blocked: bool,
    /// Outcome literal; "preconditionNotSatisfied" when blocked by preconditions.
    pub outcome: Option<String>,
    /// Result from the agent invoker if invocation proceeded.
    pub result: Option<AgentResult>,
    /// Provenance record ID of the emitted capabilityInvocation record.
    pub provenance_record_id: String,
}

/// Executes agent invocations against durable workflow processes (ADR 0064).
pub trait AgentRuntime {
    /// Invokes an agent capability after evaluating FEL preconditions and input rights.
    /// Emits `capabilityInvocation` provenance records per AI §3.3.1.
    ///
    /// # Errors
    /// Returns an error when process lookup, kernel resolution, or invocation fails.
    fn invoke_agent(
        &mut self,
        process_id: &str,
        agent_id: &str,
        capability_id: &str,
        task: AgentTask,
    ) -> Result<AgentInvocationDecision, RuntimeError>;
}

/// Executes durable WOS runtime commands.
///
/// This trait is the center seam for runtime backends. It captures the
/// spec-facing command surface without committing callers to the current
/// in-memory `WosRuntime` implementation.
pub trait DurableRuntime {
    /// Creates and persists a new workflow process.
    ///
    /// # Errors
    /// Returns an error when process creation, kernel resolution, evaluation,
    /// or persistence fails.
    fn create_process(
        &mut self,
        request: CreateProcessRequest,
    ) -> Result<WorkflowProcess, RuntimeError>;

    /// Creates a process with explicit host-resolved human assignments.
    ///
    /// # Errors
    /// Refuses on backends without explicit binding support, including empty bindings.
    fn create_process_with_actor_bindings(
        &mut self,
        _request: CreateProcessRequest,
        _bindings: Vec<wos_core::instance::HumanActorBinding>,
    ) -> Result<WorkflowProcess, RuntimeError> {
        Err(RuntimeError::UnsupportedBinding(
            "explicit human assignments".into(),
        ))
    }

    /// Loads the canonical workflow process state.
    ///
    /// # Errors
    /// Returns an error when the process cannot be found or loaded.
    fn load_process(&self, process_id: &str) -> Result<WorkflowProcess, RuntimeError>;

    /// Appends an event to the durable queue.
    ///
    /// # Errors
    /// Returns an error when the instance cannot be found, timestamping fails,
    /// or persistence fails.
    fn enqueue_event(&mut self, process_id: &str, event: PendingEvent) -> Result<(), RuntimeError>;

    /// Drains a single queued event.
    ///
    /// # Errors
    /// Returns an error when loading, evaluation, host interaction, or
    /// persistence fails.
    fn drain_once(&mut self, process_id: &str) -> Result<DrainOnceResult, RuntimeError>;

    /// Drains until the instance becomes idle.
    ///
    /// # Errors
    /// Returns an error when any `drain_once` step fails.
    fn drain_until_idle(&mut self, process_id: &str) -> Result<Vec<DrainOnceResult>, RuntimeError>;

    /// Persists a task draft artifact.
    ///
    /// Responses retain their original admitted text through storage and replay.
    ///
    /// # Errors
    /// Returns an error when authorization, task lookup, validation, or
    /// persistence fails.
    fn persist_task_draft(
        &mut self,
        task_id: &str,
        response: integrity_canonical::ResponseJson,
        actor_id: &str,
        idempotency_token: Option<&str>,
    ) -> Result<PersistDraftResult, RuntimeError>;

    /// Records an authorized UI dismissal while keeping the task resumable.
    ///
    /// Atomically retains exact reason, original provenance ID/time and replay evidence.
    /// The required token is preserved across retries. Replay precedes historical
    /// engine authorization; the host still checks current access and output policy.
    /// This command never calls the presentation sink.
    ///
    /// # Errors
    /// Returns an error when authorization, task lookup, resolution, timestamp
    /// formatting, replay evidence validation, key conflict or persistence fails.
    fn dismiss_task(
        &mut self,
        task_id: &str,
        reason: &str,
        actor_id: &str,
        idempotency_token: &str,
    ) -> Result<DismissTaskResult, RuntimeError>;

    /// Submits a completed task response.
    ///
    /// Signature commitments read the admitted text, never its parsed numeric view.
    ///
    /// # Errors
    /// Returns an error when authorization, resolution, validation,
    /// evaluation, or persistence fails.
    fn submit_task_response(
        &mut self,
        task_id: &str,
        response: integrity_canonical::ResponseJson,
        actor_id: &str,
        idempotency_token: Option<&str>,
    ) -> Result<TaskSubmissionResult, RuntimeError>;

    /// Accepts a binding-native intake handoff through the host-side intake seam.
    ///
    /// # Errors
    /// Returns an error when the binding is unsupported or the adapter rejects
    /// the intake handoff.
    fn accept_intake_handoff(
        &mut self,
        binding: &str,
        request: IntakeAcceptanceRequest,
    ) -> Result<IntakeAcceptanceDecision, RuntimeError>;

    /// Loads an append-only provenance window.
    ///
    /// # Errors
    /// Returns an error when the instance cannot be found or loaded.
    fn load_provenance_window(
        &self,
        process_id: &str,
        cursor: usize,
        limit: usize,
    ) -> Result<Vec<ProvenanceRecord>, RuntimeError>;

    /// Loads an ADR-0061 custody append window.
    ///
    /// # Errors
    /// Returns an error when the instance cannot be found or a provenance
    /// record cannot be canonicalized into custody append input form.
    fn load_custody_append_window(
        &self,
        process_id: &str,
        cursor: usize,
        limit: usize,
        context: CustodyAppendContext,
    ) -> Result<Vec<CustodyAppendInput>, RuntimeError>;

    /// Stamps a custody receipt onto the matching provenance record.
    ///
    /// # Errors
    /// Returns an error when the instance or provenance record cannot be
    /// located, or when persistence fails.
    fn apply_custody_receipt(
        &mut self,
        process_id: &str,
        record_id: &str,
        receipt: CustodyAppendReceipt,
    ) -> Result<(), RuntimeError>;

    /// Invokes an agent capability after verifying capability selection,
    /// evaluating FEL preconditions, checking required input rights, and validating input.
    /// Emits `capabilityInvocation` provenance records per AI §3.3.1.
    ///
    /// # Errors
    /// Returns an error when process lookup, kernel resolution, or invocation fails.
    fn invoke_agent(
        &mut self,
        _process_id: &str,
        _agent_id: &str,
        _capability_id: &str,
        _task: AgentTask,
    ) -> Result<AgentInvocationDecision, RuntimeError> {
        Err(RuntimeError::Evaluator(
            "agent invocation not implemented".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use stack_common_typeid::testing::fixture_minter;

    #[test]
    fn commit_attempt_failure_fixture_preserves_each_durable_failure_class() {
        let cases = [
            (
                AppendFailure::Retryable {
                    reason: AppendRetryReason::Timeout,
                    detail: "timeout".into(),
                },
                json!({"class":"retryable","reason":"timeout"}),
                "networkTimeout",
                2,
                5000,
            ),
            (
                AppendFailure::BudgetExhausted {
                    reason: AppendRetryReason::DependencyUnavailable,
                    detail: "unavailable".into(),
                    total_attempts: 4,
                    total_elapsed_ms: 9000,
                },
                json!({"class":"budgetExhausted","reason":"dependencyUnavailable","totalElapsedMs":9000}),
                "substrateDown",
                4,
                0,
            ),
            (
                AppendFailure::Terminal {
                    reason: AppendTerminalReason::HashConflict,
                    detail: "conflict".into(),
                },
                json!({"class":"terminal","reason":"hashConflict"}),
                "hashConflict",
                2,
                0,
            ),
        ];
        let hash = "a".repeat(64);
        for (failure, payload, kind, attempts, budget) in cases {
            let record = failure.to_commit_attempt_failure(&fixture_minter(), &hash, 2, 5000);
            assert_eq!(
                record.record_kind,
                wos_core::ProvenanceKind::CommitAttemptFailure
            );
            assert_eq!(
                record.event.as_deref(),
                Some("wos.kernel.commit_attempt_failure")
            );
            assert_eq!(
                record.data.unwrap(),
                json!({
                    "targetEventHash": hash, "failureKind": kind, "attemptCount": attempts,
                    "retryBudgetRemainingMs": budget, "errorPayload": payload
                })
            );
        }
    }
}
