// Rust guideline compliant 2026-02-21

//! Generic runtime orchestration for WOS processors.
//!
//! This crate owns runtime commands, atomic persistence boundaries, task
//! lifecycle coordination, and binding dispatch. Binding-specific behavior
//! lives in separate adapter crates.
//!
//! Task draft/submit commands and artifacts own Integrity `ResponseJson`, admitted
//! from original JSON text. Semantic adapters read its parsed view; commitments
//! read its text. Auxiliary artifacts and staged task commands encode `response`
//! as a JSON string so buffered Value storage cannot round its numerical digits.
//! Lost-source object snapshots refuse explicitly; this crate performs no migration.

pub mod binding;
pub mod cloudevents;
pub mod companion;
mod durable;
pub mod governance;
pub mod intake;
pub mod integration;
pub mod integration_handlers;
pub mod milestones;
pub mod policy_decision;
mod response_text;
pub mod restate_fixture_support;
pub mod runtime;
pub mod store;
pub mod studio_api;

pub use binding::{
    BindingError, BindingRegistry, CaseMutationBundle, ContractBindingAdapter, PreparedTask,
    SignatureAdmissionFailure, SignatureAdmissionFailureReason, SignatureEvidence,
    SignaturePrimitiveStatus, SubmissionValidation,
};
pub use companion::ReferenceCompanionPolicy;
#[doc(inline)]
pub use durable::{AgentInvocationDecision, AgentRuntime, AppendFailure, AppendRetryReason, AppendTerminalReason, DurableRuntime};
pub use intake::{
    AutoCreatePublicIntakePolicy, IntakeAcceptanceAdapter, IntakeAcceptanceDecision,
    IntakeAcceptanceOutcome, IntakeAcceptancePolicy, IntakeAcceptanceRegistry,
    IntakeAcceptanceRequest, IntakeCaseDefinition, IntakeCaseDisposition, IntakeCaseIntent,
    IntakeInterpretation, IntakePolicyContext, IntakeRecordStatus, ManualReviewIntakePolicy,
    NoopIntakeAcceptancePolicy, ProcessAllocation, ProcessCreationSnapshot,
    PublicIntakeDisabledPolicy, TaskCreationSnapshot,
};
pub use integration::{
    CallbackPhase, IntegrationBinding, IntegrationBindingKind, IntegrationContractRef,
    IntegrationDispatchMode, IntegrationProfileDocument, TargetWorkflow,
};
pub use restate_fixture_support::{
    FixtureResolverError, MinimalFixtureFormspecAdapter, SharedInMemoryStore,
    SignatureFixtureResolver, restate_signature_fixture_bindings,
    restate_signature_fixture_runtime, signature_runtime_fixture_kernel,
    signature_runtime_fixture_profile,
};
#[doc(inline)]
pub use runtime::reference_signature::{
    SelectedDeterminationSignatureVerifier, SelectedDocumentSigningKey,
};
#[doc(inline)]
pub use runtime::{
    CapturedIntakeSignature, CapturedSignatureSigner, Clock, CompanionPolicy,
    CompletionRequirementKind, CreateProcessRequest, DismissTaskResult, DrainOnceResult,
    HttpPostureResolver, IntakeSignatureSelection, MigrationMap, MigrationOutcome,
    PersistDraftResult, PostureDeclaration, PostureResolver, ResolvedPostureDeclaration,
    RuntimeError, StatusUse, require_idle, require_lifecycle_reason, require_status,
    status_admits, RuntimeEventContext, RuntimeEventDecision, SIGNATURE_PROFILE_KEY_EXTENSION,
    SIGNATURE_PROFILE_REF_EXTENSION, SIGNATURE_STEP_ID_EXTENSION, SignatureProfileDocument,
    StaticPostureResolver, SystemClock, TaskSubmissionResult, TrellisCustodyAppendFailure,
    TrellisCustodyAppendHandler, TrellisCustodyAppendOutcome, TrellisCustodyAppendStage,
    TrellisCustodyAppender, WosRuntime, populate_provenance_record_fields, stamp_provenance,
    task_outcome_metadata_matches, task_process_id, task_signature_metadata_supported,
};
#[doc(inline)]
pub use runtime::{
    CaseProcessMembership, DeferredOutboundEvent, NativeCommandKey, NativeIntakeBindingOperation,
    NativeIntakeChange, NativePreparationError, NativePreparationFailure, NativePreparationPolicy,
    NativePresentationAcknowledgement, NativePresentationArtifactIdentity,
    NativePresentationInvocationOutcome, NativeProcessChange, NativeReadOnlyDependency,
    NativeRecoveryReference, NativeRuntimeCommand, NativeRuntimeOutcome, NativeRuntimeSnapshot,
    NativeTaskBindingOperation, PendingNativePresentationIntent, PreparedNativeCommand,
};
#[doc(inline)]
pub use store::{
    DismissalReplay, InMemoryStore, IntakeRecord, ProvenanceCustodyUpdate, ReplayKey,
    ReplayOperation, ReplayValue, RuntimeAuxFields, RuntimeRecord, RuntimeStore, StoreError,
    TaskArtifact, TaskArtifactKind, runtime_aux_from_json, runtime_aux_to_json,
};
pub use wos_core::business_calendar::BusinessCalendarDocument;
#[doc(inline)]
pub use wos_core::instance::HumanActorBinding;
#[doc(inline)]
pub use wos_events::custody::{
    CustodyAppendContext, CustodyAppendError, CustodyAppendInput, CustodyAppendMetadata,
    CustodyAppendReceipt,
};

#[cfg(test)]
mod typeid_stack_common_contract {
    //! TWREF-004 — `stack-common-typeid` is the single mint/parse surface; regression guard for
    //! urn prefix handling that previously lived on the retired `wos_core::typeid` shim.

    use stack_common_typeid::{
        CASE_PREFIX, PROCESS_PREFIX, extract_tenant, is_case_ledger_id, is_process_id,
        is_valid_record_type_id, is_valid_type_id, parse_case_ledger_id, parse_process_id,
        testing::{FIXTURE_TENANT, fixture_minter},
    };

    #[test]
    fn given_minted_ids_when_round_tripped_through_urn_helpers_then_matches_shared_typeid_rules() {
        let case_id = fixture_minter().mint_case_ledger_id();
        assert!(is_case_ledger_id(&case_id));
        assert_eq!(parse_case_ledger_id(&case_id), Some(case_id.as_str()));
        assert_eq!(extract_tenant(&case_id), Some(FIXTURE_TENANT));

        let case_urn = format!("urn:wos:{case_id}");
        assert_eq!(parse_case_ledger_id(&case_urn), Some(case_id.as_str()));
        assert!(!is_valid_type_id(&case_urn, Some(CASE_PREFIX)));
        assert!(!is_case_ledger_id(&case_urn));
        assert_eq!(extract_tenant(&case_urn), None);

        let process_id = fixture_minter().mint_process_id();
        let process_urn = format!("urn:wos:{process_id}");
        assert_eq!(parse_process_id(&process_urn), Some(process_id.as_str()));
        assert!(!is_valid_type_id(&process_urn, Some(PROCESS_PREFIX)));
        assert!(!is_process_id(&process_urn));

        let record_id = fixture_minter().mint_provenance_id();
        assert!(is_valid_record_type_id(&record_id));
        assert!(!is_valid_record_type_id(&format!("urn:wos:{record_id}")));
    }
}
