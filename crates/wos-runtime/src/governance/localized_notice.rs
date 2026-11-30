//! Binds a localized adverse notice to the original language and exact invocation.

use super::*;
use crate::runtime::DeferredOutboundEvent;

/// Transport metadata covered by the retained adverse proposal's content digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LocalizedNoticeContent {
    /// Exact Delivery locale.
    pub locale: String,
    /// Exact selected Delivery template key.
    pub template_key: String,
    /// Canonical digest of the Delivery template object.
    pub template_sha256: String,
    /// Exact rendered message subject.
    pub subject: String,
    /// SHA-256 of the retained UTF-8 body.
    pub body_sha256: String,
}

impl QualifiedGovernancePolicy {
    pub(crate) fn capture_original_notice_language(
        &self,
        initial_case_state: Option<&Value>,
    ) -> Result<Option<String>, RuntimeError> {
        let Some(selection) = &self.notice_locale_selection else {
            return Ok(None);
        };
        let language = initial_case_state
            .and_then(|state| state.pointer(&selection.case_state_pointer))
            .and_then(Value::as_str)
            .filter(|language| selection.templates_by_language.contains_key(*language))
            .ok_or_else(|| refused("original adverse notice language missing or unsupported"))?;
        Ok(Some(language.into()))
    }

    pub(super) fn localized_template<'a>(
        &'a self,
        prior: &RuntimeRecord,
    ) -> Result<Option<&'a wos_core::model::governance::AdverseNoticeLocaleTemplate>, RuntimeError>
    {
        let Some(selection) = &self.notice_locale_selection else {
            return Ok(None);
        };
        let original = original_language(prior)?;
        require(
            prior
                .process
                .case_state
                .pointer(&selection.case_state_pointer)
                .and_then(Value::as_str)
                == Some(original),
            "case language differs from original adverse notice language",
        )?;
        selection
            .templates_by_language
            .get(original)
            .map(Some)
            .ok_or_else(|| refused("original adverse notice language unsupported"))
    }

    pub(super) fn localized_effective_proposal(
        &self,
        context: &RuntimeGovernanceResultContext<'_>,
        evidence: &CapturedGovernanceEvidence,
        binding: &str,
    ) -> Result<AdverseNoticeProposal, RuntimeError> {
        let origin =
            context.event.origin.as_ref().ok_or_else(|| {
                refused("effective notice event lacks its native callback origin")
            })?;
        let transition = origin
            .transition_record_id
            .as_deref()
            .ok_or_else(|| refused("effective notice event lacks its callback transition"))?;
        let records = &context.prior.provenance_log;
        let action = exact_record(records.iter(), &origin.action_record_id)?;
        require(
            action.record_kind == ProvenanceKind::ActionExecuted
                && action.data.as_ref().is_some_and(|data| {
                    data["actionType"] == "emitEvent" && data["eventType"] == context.event.event
                }),
            "effective notice event origin differs",
        )?;
        let mut callbacks = records.iter().filter(|record| {
            record.record_kind == ProvenanceKind::CallbackReceived
                && record.data.as_ref().is_some_and(|data| {
                    data["bindingId"] == binding && data["transitionRecordId"] == transition
                })
        });
        let callback = callbacks
            .next()
            .ok_or_else(|| refused("effective notice callback missing"))?;
        require(
            callbacks.next().is_none(),
            "effective notice callback ambiguous",
        )?;
        let mut matched = evidence
            .notices
            .iter()
            .filter(|receipt| receipt.callback_record_ref == callback.id);
        let receipt = matched
            .next()
            .ok_or_else(|| refused("effective notice callback has no qualified send"))?;
        require(
            matched.next().is_none(),
            "effective notice callback has conflicting send evidence",
        )?;
        self.localized_notice_for_outbound(context.prior, &receipt.send_input.outbound, true)?
            .map(|(proposal, _)| proposal)
            .ok_or_else(|| {
                refused("effective notice callback does not establish a localized proposal")
            })
    }

    /// Whether this exact binding sends localized native proposals.
    #[must_use]
    pub fn sends_localized_adverse_notice(&self, binding_id: &str) -> bool {
        self.notice_locale_selection.is_some()
            && self
                .selection
                .rules
                .due_process
                .as_ref()
                .is_some_and(|due| due.notice_binding_id == binding_id)
    }

    pub(crate) fn bind_localized_notices(
        &self,
        prior: &RuntimeRecord,
        event: &PendingEvent,
        prepared: &[ProvenanceRecord],
        actions: &mut [ProvenanceRecord],
    ) -> Result<(), RuntimeError> {
        if self.notice_locale_selection.is_none() {
            return Ok(());
        }
        let history = || prior.provenance_log.iter().chain(prepared);
        let mut bound = BTreeSet::new();
        for pending in actions
            .iter_mut()
            .filter(|record| record.record_kind == ProvenanceKind::CallbackPending)
        {
            let Some(data) = &mut pending.data else {
                continue;
            };
            if !data["bindingId"]
                .as_str()
                .is_some_and(|id| self.sends_localized_adverse_notice(id))
            {
                continue;
            }
            let direct_id = data["transitionRecordId"]
                .as_str()
                .ok_or_else(|| refused("localized notice invocation lacks a native transition"))?;
            let direct = exact_record(prepared.iter(), direct_id)?;
            let mut determination = is_determination(direct).then_some(direct);
            if let Some(origin) = &event.origin
                && let Some(origin_id) = &origin.transition_record_id
            {
                let action = exact_record(history(), &origin.action_record_id)?;
                let cause = action
                    .data
                    .as_ref()
                    .ok_or_else(|| refused("localized notice event origin missing"))?;
                require(
                    match action.record_kind {
                        ProvenanceKind::ActionExecuted => {
                            cause["actionType"] == "emitEvent" && cause["eventType"] == event.event
                        }
                        ProvenanceKind::TimerFired => {
                            cause["firesEvent"] == event.event
                                && cause["transitionRecordId"] == *origin_id
                        }
                        _ => false,
                    },
                    "localized notice event origin differs",
                )?;
                let origin_facts = exact_record(history(), origin_id)?;
                if is_determination(origin_facts) {
                    require(
                        determination.is_none_or(|record| record.id == origin_facts.id),
                        "localized notice has conflicting determination origins",
                    )?;
                    determination = Some(origin_facts);
                }
            }
            let facts = determination
                .ok_or_else(|| refused("localized notice determination origin missing"))?;
            require_current(history(), &facts.id)?;
            let proposal = self.checked_localized_proposal(
                prior,
                history(),
                &facts.id,
                &data["deferredRequest"]["request"],
            )?;
            require(
                bound.insert(&facts.id)
                    && !history().any(|record| {
                        record.record_kind == ProvenanceKind::CallbackPending
                            && record
                                .data
                                .as_ref()
                                .is_some_and(|data| data["adverseProposalFactsRef"] == facts.id)
                    }),
                "localized proposal already has an outbound invocation",
            )?;
            data["adverseProposalFactsRef"] = Value::String(facts.id.clone());
            data["adverseProposalContentSha256"] = Value::String(proposal.0.content_sha256);
        }
        Ok(())
    }

    /// Resolves the unique native proposal already bound to this exact invocation.
    ///
    /// Set `require_current` when authorizing a new send. Historical evidence may
    /// refer to an older decision, such as the original decision under appeal.
    ///
    /// # Errors
    /// Refuses absent, conflicting, or modified invocation and proposal evidence.
    pub fn localized_notice_for_outbound(
        &self,
        prior: &RuntimeRecord,
        outbound: &DeferredOutboundEvent,
        require_current: bool,
    ) -> Result<Option<(AdverseNoticeProposal, LocalizedNoticeContent)>, RuntimeError> {
        if !self.sends_localized_adverse_notice(&outbound.event.binding_id) {
            return Ok(None);
        }
        require(
            prior.process.process_id == outbound.process_id
                && prior.process.definition_url == outbound.event.definition_url
                && prior.process.definition_version == outbound.event.definition_version
                && self.kernel.url.as_deref() == Some(outbound.event.definition_url.as_str())
                && self.kernel.version.as_deref()
                    == Some(outbound.event.definition_version.as_str())
                && self
                    .selection
                    .integration
                    .as_ref()
                    .and_then(|profile| profile.bindings.get(&outbound.event.binding_id))
                    == Some(&outbound.event.binding_snapshot),
            "localized notice invocation belongs to a different process or binding",
        )?;
        let request = serde_json::to_value(&outbound.event)
            .map_err(|_| refused("outbound cannot serialize"))?;
        let mut records = prior.provenance_log.iter().filter(|record| {
            record.record_kind == ProvenanceKind::CallbackPending
                && record.data.as_ref().is_some_and(|data| {
                    data["bindingId"] == outbound.event.binding_id
                        && data["invocationId"] == outbound.event.invocation_id
                })
        });
        let pending = records
            .next()
            .and_then(|record| record.data.as_ref())
            .ok_or_else(|| refused("localized notice invocation missing"))?;
        require(
            records.next().is_none() && pending["deferredRequest"] == request,
            "localized notice invocation differs or is ambiguous",
        )?;
        let facts_ref = pending["adverseProposalFactsRef"]
            .as_str()
            .ok_or_else(|| refused("localized notice determination reference missing"))?;
        if require_current {
            self::require_current(prior.provenance_log.iter(), facts_ref)?;
        }
        let result = self.checked_localized_proposal(
            prior,
            prior.provenance_log.iter(),
            facts_ref,
            &outbound.event.request,
        )?;
        require(
            pending["adverseProposalContentSha256"] == result.0.content_sha256,
            "localized notice invocation proposal digest differs",
        )?;
        Ok(Some(result))
    }

    fn checked_localized_proposal<'a>(
        &self,
        prior: &RuntimeRecord,
        records: impl Iterator<Item = &'a ProvenanceRecord> + Clone,
        facts_ref: &str,
        request: &Value,
    ) -> Result<(AdverseNoticeProposal, LocalizedNoticeContent), RuntimeError> {
        let variant = self
            .localized_template(prior)?
            .ok_or_else(|| refused("localized notice selection missing"))?;
        let template = qualify_adverse_template(&self.selection, &variant.template_key)?;
        let template_digest = stack_common_hash::canonical_json_hash(template)
            .map_err(|_| refused("template cannot canonicalize"))?;
        let (_, proposal) = retained_proposal_in(records, facts_ref)?;
        let content: LocalizedNoticeContent =
            serde_json::from_value(proposal.machine_readable["delivery"].clone())
                .map_err(|_| refused("localized proposal delivery identity missing"))?;
        require(
            request["data"]["preferredLanguage"].as_str() == Some(original_language(prior)?)
                && request["data"]["templateKey"] == variant.template_key
                && proposal.template_key == variant.template_key
                && content.template_key == variant.template_key
                && proposal.template_sha256 == template_digest
                && content.template_sha256 == template_digest
                && content.locale == variant.locale
                && content.body_sha256
                    == stack_common_hash::sha256_prefixed(proposal.human_readable.as_bytes()),
            "localized proposal locale, template or body differs",
        )?;
        Ok((proposal, content))
    }
}

fn original_language(prior: &RuntimeRecord) -> Result<&str, RuntimeError> {
    prior
        .creation
        .as_ref()
        .and_then(|creation| creation.original_adverse_notice_language.as_deref())
        .ok_or_else(|| refused("original adverse notice language missing"))
}

fn exact_record<'a>(
    records: impl Iterator<Item = &'a ProvenanceRecord>,
    id: &str,
) -> Result<&'a ProvenanceRecord, RuntimeError> {
    let mut matches = records.filter(|record| record.id == id);
    let record = matches
        .next()
        .ok_or_else(|| refused("localized notice origin record missing"))?;
    require(
        matches.next().is_none(),
        "localized notice origin record ambiguous",
    )?;
    Ok(record)
}

fn is_determination(record: &ProvenanceRecord) -> bool {
    record.record_kind == ProvenanceKind::StateTransition
        && record
            .transition_tags
            .iter()
            .any(|tag| tag == "determination")
}

fn require_current<'a>(
    mut records: impl Iterator<Item = &'a ProvenanceRecord>,
    facts_ref: &str,
) -> Result<(), RuntimeError> {
    require(
        records.any(|record| record.id == facts_ref) && !records.any(is_determination),
        "localized notice determination was superseded",
    )
}
