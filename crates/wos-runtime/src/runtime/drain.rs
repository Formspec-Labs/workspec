// Rust guideline compliant 2026-02-21

//! Event-drain command handling for the reference runtime.
//!
//! The drain path is the runtime's main orchestration loop: timer
//! materialization, companion-policy evaluation, kernel evaluation, milestone
//! firing, side-effect staging, and provenance persistence. Keeping it in its
//! own module makes the durable command boundary easier to inspect before
//! Temporal/Restate adapter spikes are introduced.

use super::process_minter;
use wos_core::eval::Evaluator;
use wos_core::{ProvenanceKind, ProvenanceRecord};

use crate::milestones::evaluate_milestones;

use super::timers::{
    annotate_timer_created_with_calendar_version, annotate_timer_created_with_convergence_error,
    materialize_due_timers, timers_to_state,
};
use super::{
    DrainOnceResult, RuntimeError, RuntimeEventContext, WosRuntime, format_timestamp,
    stamp_provenance,
};

impl WosRuntime {
    /// Drain a single event from the instance queue.
    pub fn drain_once(&mut self, process_id: &str) -> Result<DrainOnceResult, RuntimeError> {
        self.drain_once_governance(process_id, None)
    }

    pub(super) fn drain_once_governance(
        &mut self,
        process_id: &str,
        governance_request: Option<&wos_core::model::due_process::GovernanceRequest>,
    ) -> Result<DrainOnceResult, RuntimeError> {
        let now_ms = self.clock.now_ms();
        let now_iso = format_timestamp(now_ms)?;
        let mut record = self.store.load_record(process_id)?;
        super::process::require_status(
            &record.process,
            super::process::StatusUse::Evaluate("event processing"),
        )?;
        let prior = record.clone();
        let minter = process_minter(&record.process)?;
        let mut appended_provenance =
            materialize_due_timers(&mut record.process, now_ms, &now_iso)?;
        appended_provenance.extend(super::tasks::retire_expired_tasks(&mut record, &now_iso)?);

        let injected = if let Some(request) = governance_request {
            let kernel = self.resolver.resolve_kernel(
                &record.process.definition_url,
                &record.process.definition_version,
            )?;
            Some(self.reference_governance_event(&kernel, request, &now_iso)?)
        } else {
            None
        };
        let Some(event) = injected.or_else(|| record.process.pending_events.first().cloned())
        else {
            if !appended_provenance.is_empty() {
                // Resolve kernel for SP §5.3/§5.4 field population (due-timer
                // materialization path). The kernel is always resolvable here
                // because the instance is persisted.
                let kernel = self.resolver.resolve_kernel(
                    &record.process.definition_url,
                    &record.process.definition_version,
                )?;
                self.validate_governance_selection(&kernel)?;
                self.validate_governance_maintenance(&prior, &record)?;
                super::provenance::populate_process_provenance_fields(
                    &mut appended_provenance,
                    &kernel,
                    &record.process,
                )?;
                stamp_provenance(&mut appended_provenance, &now_iso);
                record.process.updated_at = now_iso;
                record.process.provenance_position += appended_provenance.len() as u64;
                record.provenance_log.extend(appended_provenance);
                self.store.save_record(record)?;
            }
            return Ok(DrainOnceResult::default());
        };

        if governance_request.is_none() {
            record.process.pending_events.remove(0);
        }
        let kernel = self.resolver.resolve_kernel(
            &record.process.definition_url,
            &record.process.definition_version,
        )?;
        self.validate_governance_selection(&kernel)?;
        super::actor_bindings::validate_binding_definition(
            record.process.actor_bindings.as_deref(),
            &kernel,
            &record.process.definition_url,
            &record.process.definition_version,
        )?;
        let mut runtime_result = DrainOnceResult {
            processed_event: Some(event.event.clone()),
            processed_event_token: event.idempotency_token.clone(),
            transitions: Vec::new(),
            provenance: Vec::new(),
            created_task_ids: Vec::new(),
            emitted_events: Vec::new(),
            guard_evaluations: Vec::new(),
            policy_evaluation: None,
        };

        let drained_event_name = event.event.clone();
        self.require_native_dependency(super::NativeReadOnlyDependency::CompanionPolicy)?;
        let decision = self.companion_policy.evaluate_event(RuntimeEventContext {
            kernel: kernel.clone(),
            instance: record.process.clone(),
            event,
            now_ms,
            now_iso: now_iso.clone(),
        })?;
        runtime_result.policy_evaluation = decision.policy_evaluation;
        appended_provenance.extend(decision.provenance);

        let Some(event) = decision.event else {
            self.validate_governance_maintenance(&prior, &record)?;
            super::provenance::populate_process_provenance_fields(
                &mut appended_provenance,
                &kernel,
                &record.process,
            )?;
            stamp_provenance(&mut appended_provenance, &now_iso);
            record.process.updated_at = now_iso;
            record.process.provenance_position += appended_provenance.len() as u64;
            record.provenance_log.extend(appended_provenance.clone());
            self.store.save_record(record)?;
            runtime_result.provenance = appended_provenance;
            return Ok(runtime_result);
        };

        appended_provenance.extend(self.signature_expiry_records_for_event(
            &mut record,
            &event.event,
            event.actor_id.as_deref(),
            &now_iso,
        )?);

        let mut evaluator = Evaluator::from_instance_with_timezone(
            kernel.clone(), &record.process, now_ms, self.evaluation_timezone(),
        )
            .map_err(|error| RuntimeError::Evaluator(error.to_string()))?;
        evaluator
            .process_event(&event.event, event.actor_id.as_deref(), event.data.as_ref())
            .map_err(|error| RuntimeError::Evaluator(error.to_string()))?;
        runtime_result.transitions = evaluator.transitions().to_vec();
        runtime_result.guard_evaluations = evaluator.take_guard_evaluations();

        let actions = evaluator.take_executed_actions();
        appended_provenance.extend(self.reference_preflight(
            &kernel,
            &mut record,
            &evaluator,
            &actions,
            &runtime_result.guard_evaluations,
            governance_request,
            &now_iso,
        )?);
        appended_provenance.extend(evaluator.provenance().records().to_vec());
        // Annotate any newly created timers with calendarVersion when a calendar
        // is attached (provenance approach a — augment data field, no new variant).
        if let Some(cal) = &self.business_calendar {
            annotate_timer_created_with_calendar_version(&mut appended_provenance, cal);
        }
        record.process.configuration = evaluator.configuration().active_states().to_vec();
        record.process.case_state = evaluator.case_state_json();
        let (timer_states, convergence_error_ids) =
            timers_to_state(evaluator.timers(), self.business_calendar.as_ref())?;
        // Annotate TimerCreated records for any timers whose calendar deadline did not converge.
        annotate_timer_created_with_convergence_error(
            &mut appended_provenance,
            &convergence_error_ids,
        );
        record.process.timers = timer_states;
        self.reference_apply_timer_extensions(&mut record, &runtime_result.transitions)?;
        record.process.history_store = evaluator.history_store().clone();
        record.process.updated_at = now_iso.clone();

        let case_state_can_mutate_explicitly = record
            .provenance_log
            .iter()
            .chain(appended_provenance.iter())
            .any(|record| record.record_kind == ProvenanceKind::CaseStateMutation);
        if !runtime_result.transitions.is_empty() && case_state_can_mutate_explicitly {
            // This marker describes mutation accounting, not an additional state move.
            let mut marker = ProvenanceRecord::blank(&minter, ProvenanceKind::StateTransition);
            marker.actor_id = event.actor_id.clone();
            marker.data = Some(serde_json::json!({
                "caseStateUnchangedByTransition": true,
                "transitionEvent": event.event,
            }));
            appended_provenance.push(marker);
        }

        // Milestone firing: evaluate after the event's transition tree completes
        // (including all onEntry/onExit setData), before side-effect realization
        // (createTask/emitEvent) that would enqueue follow-on events (Kernel S4.13).
        // Records are appended in lexicographic milestone-id order so the provenance
        // stream is deterministic.
        let post_state = record.process.case_state.clone();
        let milestone_records = evaluate_milestones(&kernel, &mut record.process, &post_state)?;
        appended_provenance.extend(milestone_records);

        appended_provenance.extend(self.check_governance_result(
            crate::governance::RuntimeGovernanceResultContext {
                kernel: &kernel,
                prior: &prior,
                event: &event,
                proposed_process: &record.process,
                transitions: &runtime_result.transitions,
                provenance: &appended_provenance,
                now_ms,
                now_iso: &now_iso,
            },
        )?);

        let (created_task_ids, emitted_events, mut runtime_provenance) =
            self.apply_observed_actions(&kernel, &mut record, &actions, &now_iso)?;
        if let Some(selected) = &self.generic_governance {
            selected.policy.bind_localized_notices(
                &prior,
                &event,
                &appended_provenance,
                &mut runtime_provenance,
            )?;
        }
        appended_provenance.extend(runtime_provenance);

        let (pending_presentations, presentation_provenance) =
            self.stage_pending_tasks_for_presentation(&mut record, &now_iso)?;
        appended_provenance.extend(presentation_provenance);

        // Stamp the drain's event onto policy-application provenance
        // records that left `event = None`. The governance / AI / autonomy
        // / confidence constructors all set `event: None` because they
        // don't carry the triggering event in their construction context,
        // but the trace teaching-signal (§5.3) needs this association so
        // conformance traces can scope `policies_applied` to the right
        // trace step. Scoped strictly to `is_policy_application()` kinds
        // — kernel-layer records (state transitions, action executions)
        // already set `event` correctly in their constructors and the
        // field is load-bearing there (see `ProvenanceRecord::state_transition`).
        for prov_record in &mut appended_provenance {
            if prov_record.event.is_none() && prov_record.record_kind.is_policy_application() {
                prov_record.event = Some(drained_event_name.clone());
            }
        }
        super::provenance::populate_process_provenance_fields(
            &mut appended_provenance,
            &kernel,
            &record.process,
        )?;
        stamp_provenance(&mut appended_provenance, &now_iso);
        record.process.provenance_position += appended_provenance.len() as u64;
        record.provenance_log.extend(appended_provenance.clone());
        self.store.save_record(record.clone())?;

        self.deliver_pending_presentations(&pending_presentations)?;
        self.deliver_pending_notices(process_id)?;

        runtime_result.provenance = appended_provenance;
        runtime_result.created_task_ids = created_task_ids;
        runtime_result.emitted_events = emitted_events;
        Ok(runtime_result)
    }

    /// Drain events until the queue is empty and no timers are due.
    pub fn drain_until_idle(
        &mut self,
        process_id: &str,
    ) -> Result<Vec<DrainOnceResult>, RuntimeError> {
        let mut results = Vec::new();

        loop {
            let result = self.drain_once(process_id)?;
            let should_stop = result.processed_event.is_none();
            if should_stop {
                break;
            }
            results.push(result);
        }

        Ok(results)
    }
}
