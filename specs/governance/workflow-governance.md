---
title: WOS Workflow Governance Specification
version: 1.0.0-draft.1
date: 2026-04-09
status: draft
---

# WOS Workflow Governance Specification v1.0

**Version:** 1.0.0-draft.1
**Date:** 2026-04-09
**Editors:** Formspec Working Group
**Companion to:** WOS Kernel Specification v1.0

---

## Abstract

The WOS Workflow Governance Specification defines Layer 1 of the Workflow Orchestration Standard: the governance structures that complex, regulated, and high-stakes human workflows require. The `governance` embedded block of a `$wosWorkflow` document declares due process requirements, review protocols, data validation pipelines with assertion gates, structured audit (Reasoning and Counterfactual tiers), quality controls (review sampling, separation of duties, override authority), rejection and remediation policies, a task catalog with verifiability matrix, and screener integration for intake routing.

**ADR 0063 framing.** Per ADR 0063 §2.1, the `governance` block is *part of* the enclosing `$wosWorkflow` envelope; it is no longer a standalone Workflow Governance Document. The block governs the enclosing workflow and MUST NOT declare `targetWorkflow`, `url`, or `version` (lint `WOS-EMBED-TARGET-001` / `WOS-EMBED-IDENTITY-001`). Pre-merge prose in this spec that referenced "the Workflow Governance Document" or "targets a WOS Kernel Document via `targetWorkflow`" should be read in that light: the same content now lives under `$wosWorkflow.governance`, joined to lifecycle, actors, and case file in a single envelope. Required for `rights-impacting` and `safety-impacting` `impactLevel` per the schema's conditional `allOf`.

Layer 1 exists because human workflows need it. A pure-human benefits adjudication workflow needs due process, dual-blind review, separation of duties, data validation, and structured reasoning traces -- with zero AI involved. When AI arrives (Layer 2), it plugs into governance structures defined here.

WOS MUST NOT alter core Formspec processing semantics. WOS processors MUST delegate Formspec Definition evaluation to a Formspec-conformant processor (Core S1.4).

---

## Status of This Document

This document is a **draft specification**. It is a companion to the WOS Kernel Specification v1.0 and does not modify the kernel's processing model. It defines governance structures that attach to kernel workflows through the `lifecycleHook`, `contractHook`, and `provenanceLayer` seams. Implementors are encouraged to experiment with this specification and provide feedback, but MUST NOT treat it as stable for production use until a 1.0.0 release is published.

---

## 1. Introduction

### 1.1 Background

Government agencies, regulated industries, and organizations handling high-stakes decisions share governance requirements that predate AI:

- **Due process:** Constitutional and statutory requirements for notice, explanation, appeal, and continuation of service when adverse decisions affect individual rights (State v. Loomis, 881 N.W.2d 749 (Wis. 2016); Houston Federation of Teachers v. Houston ISD, 251 F. Supp. 3d 1168 (S.D. Tex. 2017); APA; ECOA Regulation B; OMB M-24-10; EU AI Act Art. 13-14).
- **Review protocols:** Empirically grounded procedures that produce genuine cognitive engagement during review, not checkbox confirmation (Vaccaro et al., Nature Human Behaviour, 2024; Bucinca et al., CSCW 2021; Li et al., 2024).
- **Data validation:** Staged processing with assertion gates to verify external data before consequential decisions.
- **Structured audit:** Decision traces that record which rules were applied, which evidence was consulted, and what would change the outcome.

These are human governance requirements. This specification defines them independently of AI. Layer 2 (AI Integration) extends these structures for AI-specific concerns.

**Legal sufficiency.** Governance rules defined in this specification contribute to, but do not guarantee, legal admissibility. Implementations MUST comply with the legal-sufficiency disclosure obligations in the WOS Assurance Layer §6. In particular, implementations MUST NOT imply that structured governance alone guarantees evidentiary sufficiency in any particular jurisdiction.

### 1.2 Design Goals

1. **Human-first governance.** Every structure in this layer serves pure-human workflows. AI plugs in later.
2. **Tag-based attachment.** Governance rules match on semantic transition tags from the kernel, not on specific transition identifiers.
3. **Proportional governance.** The kernel's impact level determines the strength of governance controls.

### 1.3 Scope

**Within scope:** due process requirements; review protocols; data validation pipelines; assertion gates; structured audit (Reasoning and Counterfactual tiers); quality controls; rejection and remediation policies; task catalog with verifiability matrix; delegation of authority; typed hold policies; screener integration; temporal parameter resolution; conformance profiles.

**Out of scope:** agent registration, deontic constraints, autonomy levels, confidence framework (Layer 2: AI Integration). SMT verification, equity guardrails (Layer 3: Advanced Governance). Lifecycle topology, case state, provenance Facts tier (Layer 0: Kernel).

### 1.4 Relationship to the Kernel

The `governance` embedded block governs the enclosing `$wosWorkflow` envelope's kernel surface (lifecycle, actors, case file). Per ADR 0063 §2.1, the block has no independent identity — the envelope's `url` and `version` are the sole identity boundary. Governance attaches to the kernel through three seams:

- **`lifecycleHook`:** Review protocols, due process, quality controls, delegation of authority, typed hold policies, and temporal parameter resolution attach to transitions via semantic tags.
- **`contractHook`:** Data validation pipelines validate external data against contracts.
- **`provenanceLayer`:** The Reasoning and Counterfactual tiers extend the kernel's Facts tier.

Pre-ADR-0076 prose elsewhere in this spec that uses the standalone-document framing ("a Workflow Governance Document targets a Kernel Document via `targetWorkflow`") is retained for citation stability; the canonical author-time shape is now the `governance` embedded block under a single `$wosWorkflow` envelope.

### 1.5 Notational Conventions

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and "OPTIONAL" in this document are to be interpreted as described in [BCP 14][RFC 2119] [RFC 8174] when, and only when, they appear in ALL CAPITALS, as shown here.

### 1.6 Section Numbering Note

Sections S2.9, S4.9, and S7.15 use identifier numbers that match the WOS Feature Matrix capability rows they specify, rather than the document's sequential hierarchy. This preserves stable cross-document citation anchors. In the document body, S2.9 appears within S2 Conformance, S4.9 appears within S11 Delegation of Authority, and S7.15 appears within S12 Typed Hold Policies.

---

## 2. Conformance

### 2.1 Conformance Profiles

Two profiles are defined:

**Workflow Governance Basic.** Due process requirements (S3) and review protocols (S4) are enforced. The processor correctly attaches governance rules to kernel transitions via tag matching.

**Workflow Governance Complete.** Basic conformance plus: data validation pipelines (S5), structured audit (S6), quality controls (S7), rejection and remediation policies (S8), task management (S10), delegation of authority (S11), typed hold policies (S12), and temporal parameter resolution (S13).

### 2.9 Schema Upgrade as Named Lifecycle Operation

A **schema upgrade** is an explicit migration of a workflow instance (or of referenced Formspec Definitions) to a newer definition version. Schema upgrades are named lifecycle operations distinct from ordinary instance migration.

A schema upgrade MUST:

- Be recorded as a canonical fact in the Facts tier.
- Declare the prior definition version and the new definition version.
- Declare the migration mechanism (Formspec Changelog reference, custom migration map, or declared equivalence).
- Preserve enough interpretation material to verify historical records under the definition version in effect when they were produced (cf. Kernel S9.6).
- NOT silently reinterpret historical records under newer rules.

Schema upgrades MAY apply to an individual instance, to all instances of a workflow, or to all instances within a tenant scope. The scope MUST be declared.

---

## 3. Due Process

This section is normative for workflows whose kernel declares `impactLevel` of `rights-impacting` or `safety-impacting`.

### 3.1 Adverse Decision Policy

When a workflow produces an adverse decision (denial, reduction, termination, or other unfavorable determination), the following requirements apply:

### 3.2 Notice

The maintained [notice requirement matrix](notice-requirement-matrix.md) maps the supported uses below to canonical schemas, selected host admission and executable controls.

The affected individual MUST be given notice satisfying the selected original observation before the decision takes effect. The notice MUST include:

1. The specific determination made.
2. The factual basis using individualized reason codes, not generic statements.
3. The individual's right to appeal, including the deadline and process.
4. If applicable, disclosure that an AI system assisted in the determination (extended by Layer 2).

A `noticeGracePeriod` (ISO 8601 duration) defines the minimum delay between the selected original qualifying notice observation and the decision taking effect.

A notice-dependent consequence MUST select the observation sufficient for that consequence through its original notice requirement. The generic observation vocabulary is exactly `transportAccepted`, `providerDelivered`, `openObserved`, and `recipientAcknowledged`. A selected `transportAccepted` requirement MAY be satisfied by documented successful sending. Required adverse notice MUST satisfy its selected observation before adverse effect, and the authored policy MUST select `beforeEffective`. The configured grace and appeal periods remain additional requirements.

`transportAccepted` records successful acceptance of the original message by the selected sending transport; it does not establish provider-confirmed delivery, recipient receipt, opening, reading, identity or acknowledgment. `providerDelivered` records only the selected provider's documented delivery observation. `openObserved` records only an observed open and MUST NOT be described as reading or acknowledgment. `recipientAcknowledged` requires deliberate recipient confirmation; ordinary link prefetch or scanning MUST NOT establish acknowledgment. These observations have no implicit strength ordering and MUST NOT substitute for one another.

Each selected binding MUST declare one exact observation, scope (`production` or `softwareFixture`) and anchor (`none` or `qualifiedObservation`) through the canonical notice-requirements schema. Static declaration validation MUST NOT invent an installed provider. Selected execution MUST verify that its installed adapter establishes the exact requested observation and scope before activation; an unavailable method MUST refuse with a located diagnostic and MUST NOT downgrade to sending. Explicit local SMTP capture can establish only `transportAccepted` in `softwareFixture` scope and MUST retain truthful software-test labels.

Consequences MUST be derived from actual resolved policy, binding, transition, timer and appeal uses. An ordinary informational declaration MUST NOT weaken a response-deadline, adverse-effect or appeal obligation. Ordinary status MUST use anchor `none`, start no notice-derived business deadline and authorize no protected consequence; an unselected clock/date witness is invalid. A consequence-bearing notice MUST use its selected original qualifying observation as the immutable anchor through the existing clock, period and calendar owner. Other authored timer origins remain unchanged.

Successful-send qualification MUST validate the original retained message and recipient/content identity, outbound binding/invocation, intent/attempt, process/case, selected policy/requirement and actual successful transport result. A structurally valid retained result alone does not establish success. The selected SMTP path MUST require actual accepted status, a successful 2xx code and a valid original observation timestamp. Queued, rejected, failed, absent, unknown or unresolved outcomes MUST NOT satisfy a wait or consequence. Callback names, caller-supplied timestamps, digests or passing flags MUST NOT grant evidence authority.

The processor MUST retain render time, actual physical send observation, original clock profile and governed time separately. Before rendering an absolute deadline, it MUST retain the explicit computable render assumption and resulting printed date. After actual successful sending, the existing owner MUST independently recompute the deadline from that original observation and selected clock/period/Mapping. Qualification succeeds only if the result agrees with the retained printed value. Date disagreement MUST retain the actual sent bytes/result and refuse the date-qualified consequence. It MUST NOT cause a resend, rewritten content, new issue time, shifted anchor or reset grace. Retry, delayed callback and restart MUST reuse the original successful result and qualifying time. An unresolved permanent send claim MUST NOT trigger a blind resend.

A selected mandatory notice wait MUST resolve against the exact Workflow, original Rules and separately selected IntegrationProfile. Required producer, inbound callback, consumer, timer and continuation associations MUST be present and compatible wherever the authored model exposes them. Missing context, missing required associations or an uncheckable mandatory dynamic association MUST refuse selected admission at the owning input location. Structural validation establishes only possible reachability, reachable nonfinal dead ends and closed cycles; it MUST NOT claim callback arrival, guard truth, provider identity, fairness or eventual completion. Required associations MUST occur in order on the same possible run. A valid route MUST NOT hide another reachable business wait lacking its original request or timer, or a stage with no possible ordered continuation. An explicitly typed independent permanent inbound receipt region may register its listener before a business send; it MUST NOT start business work on entry and still requires the actual original pending-request association before callback effects.

Several distinct outbound occurrences MAY share one exact callback binding and inbound consumer when each occurrence has an ordered route through that consumer to its required continuation. The first required stage is any actual original producer for that binding; one successful route MUST NOT hide another producer occurrence with no possible ordered callback continuation. Duplicate outbound actions at the same state/transition location remain ambiguous and MUST refuse. Runtime qualification MUST still correlate the actual invocation, original message and proposal; alternative structural paths do not grant evidence authority.

Rules `noticeTimers` MAY explicitly associate an original notice with an elapsed period using `transition`, `timerId`, `duration` and `requestNoticeBindingId`. The selected start and exact unconditional consuming transition MUST resolve uniquely, preserve the authored duration and use the original qualified notice clock. A selected elapsed timer MAY start in a later business continuation after callback output Mapping; it MUST NOT consume that newly mapped value in the callback evaluation itself. Duplicate/conflicting elapsed associations and overlap with a no-response decision MUST refuse. At the actual consuming transition, the runtime MUST establish the retained timer, its actual firing, original notice association, duration, immutable deadline and elapsed governed time before effects. This does not assert that a response is absent and MUST NOT create a no-response determination or its reasoning. Existing `timeoutDecisions` still require their complete absence-of-timely-response evidence.

Original Rules MUST use the closed core-owned [GovernancePolicyRules v2 schema](../../schemas/wos-governance-policy-rules.schema.json). Its `noticeRequirements` map is authoritative per binding. The original Workflow, Rules and separately selected IntegrationProfile remain distinct immutable inputs; derived associations MUST NOT become a second editable policy or a serialized passing certificate. Workflow root `bindings` is the OutputBinding array and MUST NOT be treated as the selected IntegrationProfile callback map.

The native policy qualification entry MUST run the same core-owned structural analysis and selected notice association checks as contextual lint. Composition-caller preflight alone MUST NOT establish qualification. Before activation or effects, the runtime MUST verify that the actual Workflow and IntegrationProfile are those used for qualification. Builder order, later profile replacement, absent integration and RPC composition MUST NOT bypass this check. Missing mandatory context or coverage MUST refuse before initialization or persistence. Static declaration validity does not establish installed provider support or authenticate an individual send result. A selected callback-output clock MUST start in an explicitly authored later emitted-event continuation or an explicitly selected `noticeTimers` continuation: callback output Mapping runs after evaluation, so the inbound transition and its immediate target entry cannot consume the newly mapped anchor in that same evaluation. The processor MUST refuse that uncheckable same-evaluation association rather than read an absent or stale value.

Notice assembly is deterministic. An `adverse-decision` transition records a proposed determination separately from applying its adverse consequence. The processor MUST retain the original pre-transition Facts-tier `caseFileSnapshot`, its digest, the actual determining transition location and firing provenance ID, and the determination time. The transition MUST NOT itself apply an adverse consequence before required notice, signature, explanation, appeal and continuation checks pass.

When notice is required, the processor MUST assemble its authoritative content after any required approval, from that retained determination, its actual assembled explanation, selected appeal/continuation policy and selected Delivery template. Determination time, immutable notice issue time, transport acceptance time and qualified delivery/receipt time are distinct facts. A concrete printed appeal deadline MUST use an explicitly selected computable anchor. Before rendering an absolute deadline, the selected owner MUST retain its explicit computable render assumption and resulting printed date. After actual observation it MUST recompute through the original clock, period and calendar owner, and refuse date disagreement without changing the original work. Retained notice bytes MUST NOT be rewritten to repair that disagreement. Identical retained inputs, selected anchors and templates MUST produce byte-identical machine-readable content and human-readable prose. Model-generated Narrative-tier content MUST NOT be the authoritative notice.

The generic before-effective policy accepts either `noticeTemplateKey` or `noticeLocaleSelection`. The latter reads the exact original admitted language at `caseStatePointer` at process creation and retains it with the creation record. `templatesByLanguage` explicitly maps that value to a Delivery locale and template key. Each selected template MUST use that exact locale. Missing or unsupported original language and changed or conflicting language evidence MUST refuse. A locale alias requires an authored entry.

The processor MUST retain the localized proposal's determination reference, locale, template key and digest, subject, exact UTF-8 body and body digest. Before staging a send it MUST bind the invocation to that exact proposal through the actual determination transition or its retained emitted-event or timer origin. The delivery owner MUST qualify the original language and independently pinned Delivery selection and send the retained bytes verbatim. The generic localized profile supports a relative appeal window under the original qualified observation. It MUST preserve the qualified observation and exact callback association before applying the adverse effect and MUST refuse a conflicting or superseded proposal. Review and appeal continue to use the exact original determination and qualified observation.

When filing instructions ask the applicant to supply the original determination reference, the selected template can render the exact `proposalFactsRef` in the applicant's notice. For a verified timeout, the selected Delivery template can use `x-wos-timeoutExplanation` to render the absence of a timely correction and its counterfactuals in the notice locale. That copy uses the original verified response period, start, deadline and excluded factors. The native Reasoning and Counterfactual records retain their original evidence and wording.

The bounded native profile in [Native due-process execution](reference-execution.md) defines exact configuration, command, state and result types and its supported timing/evidence matrix. It supports `beforeEffective` notice with an immutable issue-time appeal anchor and qualified-receipt grace anchor only when actual fixture-qualified receipt occurs at that same issue instant. Other anchor/evidence combinations require their own qualified execution profile and MUST refuse in that bounded profile. This restriction does not turn fixture evidence into production or legal delivery qualification.

Notice success facts such as `noticeSent` MUST be emitted only after the selected profile's actual required observation is admitted, retaining the exact observation/scope and original evidence references. For the generic send-sufficient selection, actual accepted successful sending can establish that fact. Pending or failed outcomes cannot. A named bounded reference profile MAY retain its stricter fixture-receipt success rules; those rules MUST NOT be imposed on all generic selections or interpreted as production receipt guarantees. The deterministic adverse-notice fact MUST retain `data.source = "deterministic"`, `data.machineReadable.kind = "adverseDecisionNotice"`, the original `snapshotSha256`, notice identity and actual evidence references. Notice bytes, correlation and established anchors remain immutable across retry and recovery.

For `rights-impacting` workflows, the processor MUST maintain a respondent ledger that records the selected notice requirement, actual admitted observation and scope, original time, and appeal deadlines for each affected individual. Receipt and acknowledgment MUST be recorded only when established and MUST NOT be inferred from sending. Formspec Definitions that collect personal data in rights-impacting workflows MUST use the Respondent Ledger (Formspec Response S4) to track consent and data subject rights.

### 3.3 Explanation

| Level | Description | When Required |
|-------|-------------|---------------|
| `individualized` | Specific factual reasons tied to the individual's case. | REQUIRED for `rights-impacting`. |
| `categorical` | Category-level explanation. | RECOMMENDED for `operational`. |
| `aggregate` | System-level transparency without individual explanation. | Minimum for `informational`. |

### 3.4 Counterfactual Explanation

When the kernel's `impactLevel` is `rights-impacting`, adverse decision explanations MUST include counterfactuals:

- **Positive counterfactual:** What controllable factors would change the outcome.
- **Negative counterfactual:** What irrelevant factors, including protected characteristics, did NOT affect the outcome.

This is a legal and due process requirement that predates AI. It exists because an affected individual has a right to understand what they can change and what did not matter.

Individualized and positive/negative counterfactual explanation requirements apply independently of the selected execution profile. `dueProcess.execution` selects the bounded `referenceDueProcess/1` configuration; general authoring validation MUST NOT require that selection solely because a workflow is rights-impacting. Omitting that selection does not establish runtime capability or waive explanation/evidence requirements, which the selected qualified execution owner MUST enforce.

### 3.5 Appeal

1. An appeal MUST be reviewed by a human adjudicator independent of the original determination.
2. Filing an appeal MUST produce a provenance record.
3. The appeal process MUST be described in the adverse decision notice.

A response deadline, adverse-effect grace period or appeal window MUST retain one selected qualifying observation kind, its original immutable qualifying time and the selected period/calendar rule. Replay, delayed command execution, retry and restart MUST reuse that anchor and the resulting deadline. A failed or unknown qualifying clock MUST NOT be replaced by command time, render time or a transport acceptance timestamp of another observation class. An appeal window MUST use the original adverse notice and proposal association; historical receipt evidence does not authorize a new send.

### 3.6 Continuation of Service

When the appeal mechanism's `continuationOfServices` property is `true`, the workflow MUST include topology that freezes adverse impacts and maintains current service levels during the appeal window. This is a structural workflow requirement, not a policy preference.

The embedded `AppealMechanism` declares continuation through `continuationOfServices`, optional `continuationPolicyRef`, and optional `continuationScope` (`schemas/wos-workflow.schema.json#/$defs/AppealMechanism`). The canonical schema defines no `ContinuationPolicy` collection or standalone Due Process Config document. A `continuationPolicyRef` names a policy selected by the deployment; accepting the string does not establish that a processor can resolve or enforce it. An unresolvable reference MUST emit a configuration warning in provenance; the processor MAY then use `continuationScope` when supported. When `continuationOfServices` is true and neither the selected policy nor `continuationScope` supplies an enforceable service scope, the processor MUST emit a configuration error. The declaration alone does not fulfill the continuation promise.

### 3.7 Governance Attachment

Due process requirements attach to transitions tagged `adverse-decision` via the `lifecycleHook` seam (Kernel S10.4). When a transition tagged `adverse-decision` fires, the processor MUST enforce the due process policy declared in the Workflow Governance Document.

Due process, review protocol bindings, and hold policies MAY include a `scope` property -- a FEL guard expression evaluated against the evaluation context (Kernel S7). When present, the rule applies only to instances where the scope expression evaluates to `true`. When absent, the rule applies unconditionally. Governance scoping is a core engine concern because the scoping expression participates in the deterministic evaluation -- two conformant processors MUST agree on which governance rules apply to which instances.

### 3.8 Explanation Assembly

When a transition tagged `adverse-decision` (Kernel S4.12) fires, the processor MUST assemble a structured explanation from provenance. This explanation satisfies the due process requirement of §3.3 (individualized explanation) and §3.4 (counterfactual explanation) that affected individuals receive an individualized explanation of the decision.

The assembly algorithm is deterministic -- two conformant processors MUST produce the same explanation structure from the same provenance log.

Select records through their declared typed association: `relatedTransition` for native reference records and `factsRecordRef` for typed human records. Selection MUST resolve to the actual saved determining Facts record; a case identifier, equal event label or matching prose is insufficient. The following pseudocode shows the reference association; typed human records use their declared Facts reference while preserving the same authority and timestamp ordering.

#### 3.8.1 Assembly Algorithm

```
function assembleExplanation(provenanceLog, transition):
    # Step 1: Collect Reasoning tier records for this determination
    reasoning = provenanceLog.filter(
        tier="reasoning",
        relatedTransition=transition.id
    )

    # Step 2: Collect Counterfactual tier records
    counterfactual = provenanceLog.filter(
        tier="counterfactual",
        relatedTransition=transition.id
    )

    # Step 3: Separate positive and negative counterfactuals
    positive = counterfactual.filter(type="positive")
    negative = counterfactual.filter(type="negative")

    # Step 4: Order reasoning elements
    #   Primary sort: rule authority (statute > regulation > policy)
    #   Secondary sort: chronological order within each authority level
    reasoning.sort(
        key=lambda r: (authorityRank(r.authority), r.timestamp)
    )

    # Step 5: Assemble the explanation structure
    return {
        "transitionId": transition.id,
        "determination": transition.tags,
        "reasoning": reasoning,
        "positiveCounterfactual": positive,
        "negativeCounterfactual": negative,
        "assembledAt": now()
    }
```

#### 3.8.2 Authority Ranking

Reasoning elements are ordered by the authority of the rule that produced them:

| Rank | Authority Type | Description |
|------|---------------|-------------|
| 1 | `statute` | Statutory or legislative authority. |
| 2 | `regulation` | Regulatory or administrative rule. |
| 3 | `policy` | Organizational policy or standard operating procedure. |
| 4 | `guideline` | Non-binding guidance or best practice. |

When an authority type is not specified on a reasoning record, it defaults to `policy` (rank 3). This ranking is the same enum declared on `RuleReference.sourceAuthority` (§6.2); explanation assembly orders reasoning elements from higher-authority sources first.

#### 3.8.3 Explanation Structure

The assembled explanation is a JSON structure, not rendered text. Rendering the explanation into a human-readable format (PDF, HTML, plain text, accessible alternative) is the host's responsibility via the **ReportRenderer** host interface (defined in Kernel §13 Formspec Coprocessor + host-interface contract; the interface relocated from the Runtime Companion §12.7 to the kernel as part of ADR 0076 step 3a — until that absorption lands the canonical reference is Runtime Companion §12.7).

The explanation structure:

| Property | Type | Description |
|----------|------|-------------|
| `transitionId` | string | Identifier of the transition that produced the adverse decision. |
| `determination` | array of string | Semantic tags from the transition. |
| `reasoning` | array of ReasoningRecord | Ordered reasoning elements. |
| `positiveCounterfactual` | array of CounterfactualRecord | What the affected individual could change to alter the outcome. |
| `negativeCounterfactual` | array of CounterfactualRecord | What did NOT affect the outcome (e.g., protected characteristics). |
| `assembledAt` | string (datetime) | ISO 8601 timestamp of assembly. |

The deterministic notice-assembly obligation in §3.2 (byte-identical machine-readable artifact and human-readable prose under identical inputs) operates over this same explanation structure: the notice rendered for an adverse decision derives from the assembled explanation plus the appeal configuration and Notification Template.

---

## 4. Review Protocols

This section is normative.

Review protocols address the empirical finding that naive review (presenting a recommendation and asking for confirmation) degrades decision quality. These protocols apply to ANY review step -- human reviewing human work, human reviewing external data, or (with Layer 2) human reviewing agent output.

### 4.1 Protocol Definitions

| Protocol | Semantics | Empirical Basis |
|----------|-----------|-----------------|
| `independentFirst` | Reviewer forms and records an independent assessment before any recommendation is revealed. The interface MUST enforce this ordering. | Bucinca et al. (CSCW 2021): cognitive forcing functions reduce overreliance on recommendations. |
| `considerOpposite` | After viewing a recommendation, the reviewer articulates reasons the recommendation might be wrong before confirming. | Anchoring bias research: consider-the-opposite debiases initial judgments. |
| `calibratedConfidence` | Calibrated confidence scores displayed alongside the recommendation. Per-field scores shown when available. Low-confidence fields visually highlighted. | Li et al. (2024): miscalibrated confidence impairs appropriate reliance. |
| `dualBlind` | Two independent reviewers assess the case without seeing each other's assessment. Results are reconciled. | Standard practice for high-stakes adjudication. |
| `unassisted` | No recommendation or assistance is provided. The task is performed entirely by the reviewer's professional judgment. | Baseline for tasks requiring unmediated professional judgment. |

### 4.2 Protocol Combination

Multiple protocols MAY be combined on a single review step. When `independentFirst` is specified, the processor MUST enforce that the reviewer's independent assessment is recorded before any recommendation is accessible.

### 4.3 Governance Attachment

Review protocols attach to transitions tagged `review` via the `lifecycleHook` seam. A governance document declares: "all transitions tagged `review` use protocol `independentFirst`." This applies across the workflow without naming specific transitions. Transition-specific overrides are available when tag-based governance is not specific enough.

---

## 5. Data Validation Pipelines

This section is normative.

### 5.1 Overview

A data validation pipeline is a staged processing chain where each stage validates data against contracts with assertion gates between stages. Pipelines validate ANY untrusted data source -- external documents, third-party data feeds, imported records, or (with Layer 2) agent output.

### 5.2 Pipeline Structure

| Property | Type | Required | Description |
|----------|------|----------|-------------|
| `id` | string | REQUIRED | Unique pipeline identifier. |
| `stages` | array of Stage | REQUIRED | Ordered processing stages. |
| `description` | string | OPTIONAL | Human-readable pipeline description. |

### 5.3 Stage Types

| Type | Description |
|------|-------------|
| `contract-validation` | Validate data against a Formspec Definition or JSON Schema contract. |
| `assertion-gate` | Apply assertion checks between processing stages. |
| `transform` | Transform data using Formspec Mapping DSL (Mapping S2.4) or implementation-defined transformation. |
| `human-review` | Route to a human for review. |

### 5.4 Assertion Gates

Assertion gates are deterministic validation checks applied between pipeline stages. Each gate produces a pass/fail result with structured evidence.

| Gate Type | Description | Verification Method |
|-----------|-------------|-------------------|
| `source-grounded` | Extracted values must appear in the source document. | String/value matching against source. |
| `arithmetic` | Computed values must satisfy arithmetic constraints. | Recomputation. |
| `range` | Values must fall within declared ranges. | Bounds check. |
| `consistency` | Values must not contradict values from prior stages. | Cross-reference. |
| `format` | Values must conform to declared format constraints. | Parse check. |
| `cross-document` | Values must be consistent across multiple documents. | Cross-document matching. |
| `temporal` | Date/time values must satisfy temporal ordering constraints. | Temporal comparison. |

### 5.5 Pipeline Provenance

Each pipeline stage MUST record its inputs, outputs, and gate results in provenance. The pipeline's risk profile is determined by the weakest validation gate, not the most powerful processing stage.

### 5.6 Governance Attachment

Data validation pipelines attach via the `contractHook` seam (Kernel S10.2). Pipelines are triggered when data enters the workflow from external sources or when contract validation is required at a processing boundary.

---

## 6. Structured Audit

This section is normative.

### 6.1 Overview

Structured audit extends the kernel's Facts tier (Kernel S8) with two interpretive tiers. These tiers serve human decisions as much as any future AI decisions.

Audit claims must be **testable** in the sense of Kernel §1.2 Design Goal 6 (verifiability): every normative Reasoning or Counterfactual tier requirement in this section MUST either (a) be enforceable by schema constraint, (b) produce a lint rule that rejects documents violating it, or (c) reduce to a conformance fixture demonstrating compliant vs. non-compliant behavior. Prose describing audit shape without a corresponding test is not normative — it belongs in the companion or in non-normative commentary. Authors adding a new audit obligation here MUST also add the corresponding test artifact.

### 6.2 Reasoning Tier

The Reasoning tier records how a decision was reached.

Reasoning records identify the actual determining Facts record and retained snapshot. Attributable human evidence retains its accepted task artifact, actual actor and selected evidence Mapping association. These associations require execution and source qualification; schema shape alone does not establish them.

The structured fields are:

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `rulesApplied` | array of RuleReference | REQUIRED | Which rules were applied, with authority citation. |
| `evidenceConsulted` | array of EvidenceReference | REQUIRED | Which evidence was examined. |
| `criteriaChecked` | array of CriterionResult | REQUIRED | Which criteria were checked and their results. |
| `decisionRequirements` | DecisionRequirements | OPTIONAL | Declaration of required inputs, applicable rules, and citing authority. |

A **RuleReference** identifies a rule that was applied in a decision, with its authoritative source:

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `ruleId` | string | REQUIRED | Identifier of the rule (e.g., statute section, regulation paragraph, policy ID). |
| `description` | string | OPTIONAL | Human-readable summary of the rule. |
| `sourceAuthority` | enum | OPTIONAL | Authority level of the rule's source. One of: `statute` (rank 1), `regulation` (rank 2), `policy` (rank 3), `guideline` (rank 4). Default: `policy`. |
| `citation` | string | OPTIONAL | Formal citation to the authoritative source (e.g., "42 CFR § 435.916"). |

The `sourceAuthority` enum determines ordering in explanation assembly (§3.8.2): reasoning elements from higher-authority sources appear first. This is distinct from the `authority` property on Delegation (S11), which declares the scope of delegated power.

### 6.3 Decision Requirements

Decision requirements are metadata declarations -- they record which inputs were required, which rules from which authority, and which date-effective thresholds. They are NOT a decision engine; they declare what was needed, not how to evaluate it.

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `requiredInputs` | array of string | REQUIRED | Data fields required for this decision. |
| `applicableRules` | array of RuleReference | REQUIRED | Rules governing this decision, with regulatory citations. |
| `effectiveDate` | string (date) | OPTIONAL | Date as of which rules and thresholds apply. |

### 6.4 Counterfactual Tier

The Counterfactual tier records what would change the outcome. REQUIRED for adverse decisions in `rights-impacting` workflows.

Counterfactual records identify the actual determining Facts record and retained snapshot. Attributable human positive and negative statements describe the decision maker's judgment; they MUST NOT be represented as an evaluated alternative unless the selected native owner actually performed and retained that evaluation. The bounded reference profile retains its stricter evaluated-alternative requirements. Both forms retain their declared evidence meaning; neither substitutes for its required execution and source qualification.

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `positiveCounterfactuals` | array of Counterfactual | REQUIRED | What controllable factors would change the outcome. |
| `negativeCounterfactuals` | array of Counterfactual | REQUIRED | What irrelevant factors, including protected characteristics, did NOT affect the outcome. |

This is a due process requirement -- not AI-specific. When a caseworker applies eligibility criteria, the counterfactual records what the applicant could change to qualify (positive) and confirms that protected characteristics did not factor into the decision (negative).

### 6.5 Governance Attachment

Audit tiers attach via the `provenanceLayer` seam (Kernel S10.3). The Reasoning tier is REQUIRED for all transitions tagged `determination`. The Counterfactual tier is REQUIRED for transitions tagged `adverse-decision` in `rights-impacting` workflows.

---

## 7. Quality Controls

This section is normative.

### 7.1 Review Sampling

A configurable percentage of decisions MUST be randomly selected for quality review. The sampling configuration declares:

| Property | Type | Required | Description |
|----------|------|----------|-------------|
| `rate` | number (0-1) | REQUIRED | Fraction of decisions to sample. |
| `method` | enum | OPTIONAL | Sampling method: `random` (default), `stratified`. |
| `scope` | enum | OPTIONAL | Sampling scope: `workflow` (default), `actor`. |

### 7.2 Separation of Duties

The reviewer of a decision MUST NOT be the same actor who made the original decision.

| Property | Type | Required | Description |
|----------|------|----------|-------------|
| `scope` | enum | REQUIRED | `sameInstance` (within one workflow instance) or `global` (across all instances). |
| `excludeRoles` | array of string | OPTIONAL | Roles excluded from reviewing their own category of work. |

### 7.3 Override Authority

When a reviewer overrides a prior decision, the override MUST include:

1. **Structured rationale** explaining the basis for the override.
2. **Authority verification** confirming the reviewer has override authority.
3. **Supporting evidence** referenced by the rationale.

The runtime record shape is the `OverrideRecord` `$def` in the [merged WOS Workflow schema](../../schemas/wos-workflow.schema.json) (`#/$defs/OverrideRecord`). Each accepted override appends one OverrideRecord to provenance; records are immutable. The three required fields (`rationale`, `authorityVerification`, `supportingEvidence`) correspond to the three switches on `OverrideAuthority`: when a switch is `true`, the corresponding field MUST be non-empty in every emitted record.

### 7.4 Governance Attachment

Quality controls attach to transitions tagged `quality-check` via the `lifecycleHook` seam. Review sampling and separation of duties apply to transitions tagged `review` and `determination`.

---

## 8. Rejection and Remediation

This section is normative.

### 8.1 Rejection Policy

Pipeline stages and assertion gates declare what happens when validation fails:

| Policy | Behavior |
|--------|----------|
| `retryWithCorrections` | Return to submitter with structured explanation of what failed. |
| `escalateToSupervisor` | Route to authority with override capability. |
| `holdPendingData` | Suspend pending external data resolution. |
| `failWithExplanation` | Terminate with structured rejection record. |

### 8.2 Rejection Provenance

Every rejection MUST record:

1. Which gate or validation failed.
2. What the input was.
3. What the threshold or constraint was.
4. What would pass (when determinable).

### 8.3 Governance Attachment

Rejection policies are declared on pipeline stages and assertion gates. They compose with the kernel's lifecycle -- a rejection event triggers a lifecycle transition, which the kernel handles deterministically.

---

## 9. Task Catalog

This section is informative.

### 9.1 Verifiability Matrix

The task catalog classifies task patterns by whether their outputs can be independently verified:

| Task Pattern | Verifiable? | Verification Method |
|-------------|-------------|-------------------|
| Field extraction from document | Yes | Source-grounding: value appears in source. |
| Completeness checking | Yes | Field presence/absence against schema. |
| Document classification | Yes | Keyword/heuristic sanity check. |
| Arithmetic validation | Yes | Recomputation. |
| Date/format validation | Yes | Parse check. |
| Priority scoring | Partially | Range check, outlier detection. |
| Case summarization | Partially | Consistency check against extracted facts. |
| Sufficiency judgment | No | Requires domain expertise. |
| Credibility assessment | No | Requires domain expertise. |

Tasks in the "No" rows are determination tasks. Layer 2 SHOULD flag any attempt to assign them to an agent without appropriate governance.

### 9.2 Screener Integration

Workflows that include intake classification and routing MAY use Formspec Screener Documents (Screener S4-S8) for intake routing via Determination Records.

---

## 10. Task Management

This section is normative. Task management defines processor-side semantic requirements for task lifecycle, assignment, and SLA enforcement. These requirements are enforced by a Workflow Governance Complete processor; they are not declared in the Workflow Governance Document (the governance schema does not include task management properties). Task management is inherent in the processor's implementation of `createTask` actions (Kernel S9.2).

### 10.1 Task Lifecycle

Tasks created by kernel `createTask` actions follow this lifecycle:

| State | Description |
| ----- | ----------- |
| `created` | Task has been created but not yet assigned to an actor. |
| `assigned` | Task has been assigned to an actor but work has not started. |
| `claimed` | Actor has claimed the task and work is in progress. |
| `completed` | Actor has finished the task with a result. |
| `failed` | Task could not be completed. Triggers rejection policy if configured. |
| `delegated` | Task has been reassigned to a different actor. |
| `escalated` | Task has been escalated to a higher authority. |
| `skipped` | Task was skipped (e.g., not applicable for this case). Requires a structured rationale. |

Valid task state transitions:

- `created` -> `assigned`, `skipped`
- `assigned` -> `claimed`, `delegated`, `escalated`, `skipped`
- `claimed` -> `completed`, `failed`, `delegated`, `escalated`
- `delegated` -> `assigned`
- `escalated` -> `assigned`

Tasks in `completed`, `failed`, or `skipped` are terminal. All task state transitions MUST be recorded in provenance.

### 10.2 Assignment Roles

Tasks declare assignment roles that control who can act on the task:

| Role | Description |
| ---- | ----------- |
| `owner` | The actor responsible for the task's completion. Has full control over the task lifecycle. |
| `nominee` | An actor nominated to perform the task. Must claim the task before working on it. |
| `potentialOwner` | A pool of actors who may claim the task. First-claim-wins semantics. |
| `businessAdministrator` | An actor who can reassign, delegate, or escalate the task. Cannot perform the task itself. |
| `excludedOwner` | An actor explicitly excluded from assignment. Used to enforce separation of duties (S7.2). |

When multiple roles are specified, the following precedence applies: `excludedOwner` overrides all other roles. An actor appearing in both `potentialOwner` and `excludedOwner` is excluded.

### 10.3 Task SLA Definitions

Task SLA definitions declare time-based targets for task completion. SLAs compose with the kernel's timeout categories (Kernel S9.7) but operate at the governance level -- a timeout event fires when a kernel duration expires, while SLA violations trigger governance responses.

| Property | Type | Required | Description |
| -------- | ---- | -------- | ----------- |
| `targetDuration` | string (ISO 8601 duration) | REQUIRED | The expected completion time for this task. |
| `warningThreshold` | number (0-1) | OPTIONAL | Fraction of `targetDuration` at which a warning is generated. Default: 0.75. |
| `breachPolicy` | enum | REQUIRED | Action taken when `targetDuration` is exceeded. |

Breach policies:

| Policy | Description |
| ------ | ----------- |
| `escalate` | Escalate the task to the `businessAdministrator`. |
| `reassign` | Reassign the task from the task pool (`potentialOwner`). |
| `notify` | Notify the `businessAdministrator` but take no automated action. |
| `extend` | Automatically extend the deadline and record the extension in provenance. |

SLA evaluation uses business calendar days when a Business Calendar sidecar is present. Otherwise, SLA evaluation uses wall-clock time.

### 10.4 Task SLA Authoring

§10.3 specifies normative processor behaviour for SLAs, but without authoring surface those obligations are only fulfillable by out-of-band configuration. This subsection adds four first-class properties on `TaskPattern` (governance schema `TaskPattern` $def) so governance documents can declaratively author the SLA policy the §10.3 processor will enforce. All four properties are OPTIONAL on `TaskPattern`; when present, they MUST conform to the shapes below.

| Property | Type | Required | Description |
| -------- | ---- | -------- | ----------- |
| `slaDefinitions` | array of `SlaDefinition` | OPTIONAL | Named SLA windows measured against this task pattern. Multiple entries MAY coexist on one task (e.g. `firstResponse` plus `fullResolution`). |
| `warningThresholds` | array of `WarningThreshold` | OPTIONAL | Pre-breach notifications fired at declared lead times before any matching `slaDefinitions` entry elapses. |
| `breachPolicy` | `BreachPolicy` | OPTIONAL | Processor action when an SLA window elapses without completion: `notify`, `escalate`, `autoReassign`, or `fail`. |
| `escalationChain` | array of `EscalationStep` | OPTIONAL | Ordered ladder activated when `breachPolicy.action = escalate` or when a prior step's grace period exhausts. |

#### 10.4.1 `slaDefinitions`

Each `SlaDefinition` declares one named SLA window: `{ id, expectedDuration, calendarType, calendarRef?, startAt, startEvent? }`. `expectedDuration` MUST be an ISO 8601 duration (for example `P1D`, `PT4H`); the `P<N>BD` business-day form is a WOS extension resolved against `calendarRef`. The `"indefinite"` form is deliberately rejected here (it is valid on `HoldPolicy.expectedDuration` but not on SLAs: an indefinite SLA has no elapse point for `warningThresholds` or `breachPolicy` to fire against). `calendarType` is `wall-clock` or `business`; when `business`, the processor SHOULD resolve `calendarRef` to a Business Calendar sidecar (lint G-023). `startAt` selects the clock origin -- `assignment`, `activation`, or `custom-event`. When `startAt = custom-event`, `startEvent` is REQUIRED and MUST name a kernel event matching `^[a-zA-Z][a-zA-Z0-9_-]*$`. The pattern rejects empty strings, whitespace, and the reserved `$`-prefixed kernel event names (for example `$continuous`, `$join`, `$timeout.*`, `$compensation.complete`) which are not valid clock origins. Event-name resolution against the target kernel is enforced by lint G-029.

Examples:

```json
{ "id": "firstResponse", "expectedDuration": "PT4H", "calendarType": "wall-clock", "startAt": "assignment" }
```

```json
{ "id": "fullResolution", "expectedDuration": "P5BD", "calendarType": "business", "calendarRef": "urn:wos:sidecar:business-calendar:fy2026-federal", "startAt": "custom-event", "startEvent": "applicantResponseReceived" }
```

#### 10.4.2 `warningThresholds`

Each `WarningThreshold` is `{ beforeBreach, templateKey, notify }`. `beforeBreach` is an ISO 8601 duration specifying the lead time before any matching `slaDefinitions.expectedDuration` elapses at which the warning fires; the processor evaluates every threshold independently, so escalating leads (for example `P1D`, `PT4H`, `PT30M`) fan out multiple notifications. `templateKey` MUST resolve into a Notification Template sidecar (lint G-063) and SHOULD carry the `sla-warning` category. `notify` is a non-empty array of actor identifiers resolved per Governance §10.2 / §11.

Examples:

```json
{ "beforeBreach": "P1D", "templateKey": "slaWarning1Day", "notify": ["taskOwner"] }
```

```json
{ "beforeBreach": "PT30M", "templateKey": "firstResponseImminentBreach", "notify": ["taskOwner", "caseSupervisor"] }
```

#### 10.4.3 `breachPolicy`

`BreachPolicy` is `{ action, templateKey?, escalationStepId?, timeoutPolicy? }`. `action` is `notify` (send breach template, no state change), `escalate` (advance through `escalationChain`), `autoReassign` (rotate to another `potentialOwner`), or `fail` (transition task to `failed`, invoking the rejection policy). `templateKey` is a Notification Template sidecar key rendered on breach. `escalationStepId` is meaningful only when `action = escalate`; it names a step in this task's `escalationChain`. `timeoutPolicy.onRepeatedBreach` controls behaviour when the same pattern breaches repeatedly (`suspend`, `fail`, or `continue`). Template-key integrity is enforced by lint G-063; escalation-step integrity is enforced by lint G-066.

Examples:

```json
{ "action": "escalate", "escalationStepId": "level-1", "timeoutPolicy": { "onRepeatedBreach": "suspend" } }
```

```json
{ "action": "notify", "templateKey": "slaBreachNotice" }
```

#### 10.4.4 `escalationChain`

Each `EscalationStep` is `{ id?, level, assignTo, gracePeriod, onExhaustion }`. `id` is an OPTIONAL stable identifier matching `^[a-zA-Z][a-zA-Z0-9_-]*$`; `BreachPolicy.escalationStepId` matches a step either by numeric `level` (e.g. `level-1`) or by `id` (e.g. `supervisor`), letting authors point a breach policy at a named step without pinning to its ordinal position so inserting a new level does not silently retarget existing refs. `level` is an integer `>= 1`; levels SHOULD be contiguous starting at 1 and the processor walks them in ascending order. `assignTo` is the actor the task reassigns to when this step activates; the reassignment is recorded in provenance as a delegated task. `gracePeriod` is an ISO 8601 duration (`P<N>BD` also permitted, resolved against the SLA's declared calendar). `onExhaustion` is `escalate` (advance to the next step), `fail` (transition task to `failed`), or `ticketCreate` (open an out-of-band ticket and park the task pending manual intervention).

Examples:

```json
{ "level": 1, "assignTo": "teamLead", "gracePeriod": "PT4H", "onExhaustion": "escalate" }
```

```json
{ "level": 2, "assignTo": "divisionDirector", "gracePeriod": "P1D", "onExhaustion": "ticketCreate" }
```

#### 10.4.5 Cross-reference integrity

Cross-reference integrity across the four SLA authoring shapes is enforced by the following lint rules:

- `SlaDefinition.startEvent` MUST name a kernel event declared on the target Kernel Document (when `startAt = custom-event`; lint **G-029**).
- `BreachPolicy.escalationStepId` MUST resolve to an `EscalationStep` (by `level` or id) on the same `TaskPattern` (lint **G-066**).
- `WarningThreshold.templateKey` and `BreachPolicy.templateKey` MUST resolve through a Notification Template sidecar (lint **G-063**).
- When `SlaDefinition.calendarType = business`, `calendarRef` SHOULD be present and resolvable to a Business Calendar sidecar (lint **G-023**).

Schema enforcement in this release covers shape only; resolvability is an authoring-time lint concern. The §10.3 processor obligations remain normative regardless of which of the four properties a governance document chooses to author.

---

## 11. Delegation of Authority

This section is normative.

### 11.1 Overview

Delegation defines who is **authorized** to make specific types of determinations. This is distinct from task assignment (Kernel S3.4, which determines who performs work) and separation of duties (S7.2, which determines who may NOT review their own work). Delegation answers: "does this actor have the legal authority to sign this determination?"

In government workflows, determination authority flows from statutory grants through chains of delegation. A department head delegates signing authority to a division director, who may sub-delegate to a senior caseworker. Each delegation has a scope (impact levels, case types, dollar thresholds) and a legal basis.

### 11.2 Delegation Properties

| Property | Type | Required | Description |
|----------|------|----------|-------------|
| `id` | string | REQUIRED | Unique delegation identifier. |
| `delegator` | string | REQUIRED | Actor reference of the authority granting the delegation. |
| `delegate` | string | REQUIRED | Actor reference receiving the delegated authority. |
| `scope` | DelegationScope | REQUIRED | Limits on the delegated authority. |
| `authority` | enum | REQUIRED | Type of authority delegated: `signing`, `determination`, `review`, or `override`. |
| `legalInstrument` | string | OPTIONAL | Reference to the legal delegation order, memorandum, or statutory citation. |
| `effectiveDate` | string (date) | OPTIONAL | Date the delegation becomes active. |
| `expirationDate` | string (date) | OPTIONAL | Date the delegation expires. |
| `revocable` | boolean | OPTIONAL | Whether the delegation can be revoked. Default: `true`. |
| `revokedDate` | string (date) | OPTIONAL | Date the delegation was revoked, if applicable. |

### 11.3 Delegation Scope

| Property | Type | Required | Description |
|----------|------|----------|-------------|
| `impactLevels` | array of enum | OPTIONAL | Impact levels this delegation covers (e.g., `["operational"]`). |
| `caseTypes` | array of string | OPTIONAL | Case types this delegation covers. |
| `maxDollarThreshold` | number | OPTIONAL | Maximum dollar value for determinations under this delegation. |
| `conditions` | string (FEL) | OPTIONAL | Additional FEL expression narrowing the delegation scope. |

### 11.4 Enforcement

When a transition tagged `determination` fires (via `lifecycleHook`, Kernel S10.4 / Kernel S4.12), the processor MUST verify that the acting actor has a valid, non-expired, non-revoked delegation covering the determination's scope. Verification MUST check, in order:

1. A delegation record exists for this actor.
2. The delegation has not expired (`expirationDate` is in the future or absent).
3. The delegation has not been revoked (`revokedDate` is absent).
4. The delegation's scope covers this case (impact level, case type, value threshold; `conditions` FEL expression evaluates to `true` when present).
5. If the delegation was sub-delegated, the chain depth does not exceed `maxDelegationDepth` (§11.5).

A determination without valid delegation is a conformance error. The delegation used MUST be referenced in the provenance record for that transition.

### 11.5 Sub-Delegation

A delegate MAY further delegate authority (sub-delegation) only if the original delegation permits it. The `maxDelegationDepth` property on the governance document controls the maximum chain length. Default: `1` (no sub-delegation). This prevents unbounded delegation chains that obscure accountability.

### 4.9 Quorum-Based Delegation

<!-- absorbed-from: prior delegation companion via ADR 0076 D-3 governance consolidation. The schema (`$wosWorkflow.governance.delegation.quorum`) enforces `quorumCount` (N) and `quorumPool` (M) presence — those are not restated here as MUSTs because schema validation already covers them. The two MUSTs below are the load-bearing claims that schemas cannot encode: collusion-resistance (distinct-principal) and audit integrity (no silent reduction). -->

A delegation chain MAY require a quorum — that is, authorization by N of M distinct authorities — rather than a single delegated authority. Quorum-based delegation is a governance capability applicable to any high-stakes operation (adverse decision, irreversible lifecycle fact, exceptional access grant).

A quorum-based delegation MUST count each authority toward quorum only when it is a **distinct principal** (a single principal exercising multiple roles, or signing under multiple aliases, MUST NOT satisfy more than one slot in `quorumCount`). This is the collusion-resistance claim that distinguishes a real quorum from quorum theater.

A quorum-based delegation MUST NOT silently reduce the quorum count. Any reduction (e.g., dropping `quorumCount` from 3 to 2 because one pool member is unavailable) MUST be recorded as an explicit policy transition with provenance.

The cryptographic mechanism for proving quorum participation (threshold signatures, multi-party computation, manual countersigning) is implementation-defined and binding-specific. A monolithic implementation MAY satisfy quorum purely through database-recorded approvals.

### 11.6 Governance Attachment

Delegation enforcement attaches via `lifecycleHook` on `determination`-tagged transitions.

### 11.7 Access-Conferring Delegations and Canonical Authority Facts

Delegation validity for determinations (§11.4 — delegator standing, effective window, scope bounds, quorum, and separation of duties) remains a native workflow governance invariant.

When a delegation additionally confers access to protected resources (declaring an `accessGrant` binding a canonical principal identity to a relationship relation and target resource), the host server MUST treat that access grant as a canonical authority fact on the scope's shared `<scope>.authority` ledger:

1. **Creation**: Before persisting an access-conferring delegation, the server MUST admit a canonical `trellis.authority.grant.v1` fact through the shared authorization coordinator (`authority.grant`). If authorization refuses or cannot decide, the delegation MUST NOT be created.
2. **Revocation**: When an access-conferring delegation is revoked, the server MUST admit a canonical `trellis.authority.revocation.v1` fact for the exact granted tuple through the shared authorization coordinator (`authority.revoke`) so delegated access ends immediately under the authority freshness gate.
3. **Expiry**: An access-conferring delegation whose `expirationDate` is already in the past MUST be refused at creation. When an active access-conferring delegation expires, its expiry MUST be recorded as a canonical `trellis.authority.revocation.v1` fact on `<scope>.authority`. Determination-only delegations (with no `accessGrant`) continue to enforce validity natively without writing authority-ledger tuples.

---

## 12. Typed Hold Policies

This section is normative.

### 12.1 Overview

Government workflows frequently enter hold states -- cases suspended pending external conditions. A benefits case may be held pending applicant response, external income verification, legal review, pending legislation, or a related case's resolution. Each hold type has different expected duration, resume conditions, timeout behavior, and notification requirements.

Typed hold policies attach to kernel states tagged `hold` via the `lifecycleHook` seam (Kernel S10.4).

### 12.2 Hold Policy Properties

| Property | Type | Required | Description |
|----------|------|----------|-------------|
| `holdType` | enum | REQUIRED | The reason for the hold. Standard values: `pending-applicant-response`, `pending-external-verification`, `pending-legal-review`, `pending-legislation`, `pending-related-case`, `voluntary-hold`, `legal-hold`. Extensible via `x-` prefixed values. |
| `expectedDuration` | string | REQUIRED | ISO 8601 duration or the string `"indefinite"`. |
| `resumeTrigger` | string | REQUIRED except `legal-hold` | Event name that resumes the case from this hold. The processor listens for this event -- NOT a FEL condition polled on a schedule. `legal-hold` has no event-based resume trigger and is released only by an explicit legal-hold-release fact. |
| `timeoutAction` | enum | REQUIRED except `legal-hold` | Action when `expectedDuration` expires without the resume trigger: `escalate`, `auto-resume`, or `cancel`. `legal-hold` has no timeout action. |
| `notificationTemplateKey` | string | OPTIONAL | Key into a Notification Template sidecar for hold notifications. |
| `description` | string | OPTIONAL | Human-readable description of this hold policy. |

### 12.3 Hold Type Semantics

| Hold Type | Typical Duration | Resume Trigger | Timeout Action |
|-----------|-----------------|----------------|----------------|
| `pending-applicant-response` | P30D | `applicantResponse` | `escalate` |
| `pending-external-verification` | P14D | `verificationComplete` | `escalate` |
| `pending-legal-review` | P60D | `legalReviewComplete` | `escalate` |
| `pending-legislation` | indefinite | `legislationEnacted` | N/A |
| `pending-related-case` | indefinite | `relatedCaseResolved` | N/A |
| `voluntary-hold` | P90D | `holdReleased` | `auto-resume` |
| `legal-hold` | indefinite | N/A | N/A |

### 12.4 Interaction with Timers

<!-- absorbed-from: prior runtime companion §8.5 + governance §12 hold prose, ADR 0076 D-3 governance consolidation. The `timeoutAction` step (4) is load-bearing — without it a held case rots silently while the operator and applicant both miss the statutory clock. -->

Hold policies compose with the kernel's timer mechanism (Kernel S9.7). On entering a state tagged `hold` (Kernel S4.12), the processor:

1. Starts a hold timer using the `expectedDuration` from the matching Hold Policy (§12.2).
2. Listens for the `resumeTrigger` event declared in the Hold Policy.
3. When the resume trigger arrives, cancels the hold timer and processes the event normally.
4. When the hold timer fires, emits a `$timeout.state` event. The lifecycle handles it like any other timeout (Kernel S4.10), and the processor executes the `timeoutAction` (`escalate`, `auto-resume`, or `cancel`).

Holds with `expectedDuration: "indefinite"` (e.g., `pending-legislation`, `pending-related-case`, `legal-hold`) do NOT start a timer; they are released only when the resume trigger arrives or, for `legal-hold`, when an explicit legal-hold-release fact is recorded (§7.15).

### 12.5 Governance Attachment

Hold policies attach via `lifecycleHook` on `hold`-tagged transitions and states.

### 7.15 Legal Hold (Distinct from Workflow Hold)

A **legal hold** is a distinct hold type with statutory-override semantics. Unlike workflow holds (S12 Typed Hold Policies), which suspend a workflow pending an event or condition and expect eventual resumption, a legal hold:

- Blocks data destruction, retention expiry, and scheduled lifecycle operations regardless of ordinary workflow state.
- Survives terminal workflow states. A case under legal hold MUST NOT be purged, archived, or cryptographically erased even if the workflow has otherwise concluded.
- Does NOT have an event-based resume trigger. Release requires an explicit legal-hold-release fact, typically tied to external legal authority.
- Takes precedence over retention policies when both apply.

Implementations MUST:

- Record legal-hold placement and release as canonical facts with the authority (court order, agency directive, statutory trigger) recorded in the fact.
- Propagate legal-hold state to derived artifacts (exports, projections) so that downstream systems honor the hold.
- Log any attempt to destroy, archive, or export data under legal hold as a rejected operation with the hold reference in the rejection provenance.

Legal hold is an ORTHOGONAL dimension to workflow lifecycle state. A case MAY simultaneously be in a terminal workflow state and under an active legal hold.

---

## 13. Temporal Parameter Resolution

This section is normative.

### 13.1 Overview

Government workflows apply rules effective at specific dates, not today's date. Income thresholds, eligibility criteria, benefit rates, and filing deadlines change on known dates. The Policy Parameter Config sidecar declares date-indexed parameter values; this section defines how they resolve.

### 13.2 Resolution Mechanism

Temporal parameter resolution is a specific case of the kernel's evaluation context enrichment (Kernel S7.3). The workflow:

1. The **Policy Parameter Config sidecar** declares date-indexed parameter values and their resolution date references (e.g., `eligibilityThreshold` resolves against the `applicationDate` case state field).
2. **Layer 1** resolves each parameter to its date-effective value by looking up the parameter table at the referenced date.
3. **Layer 1** injects the resolved values into the evaluation context via `lifecycleHook`.
4. By the time any FEL expression evaluates, the context contains the correct date-effective values.

The workflow author writes `caseFile.income < parameters.eligibilityThreshold`. The resolution is automatic.

### 13.3 Composition with Business Calendar

Temporal parameter resolution composes with the Business Calendar sidecar: "the income threshold effective on the application date, adjusted for the applicable business calendar."

---

## 14. Governance in the Workflow Envelope

Governance is declared as the `governance` embedded block within a `$wosWorkflow` document. The document's `url` serves as the stable workflow identifier referenced by any companion or runtime artifact.

```json
{
  "$wosWorkflow": "1.0",
  "url": "https://agency.gov/workflows/benefits-adjudication",
  "...": "..."
}
```

The `url` value is the canonical workflow identifier. Runtime artifacts (`$wosProcess`, `$wosProvenanceLog`) and any delivery sidecar (`$wosDelivery`) join to the same `url` via their respective `targetWorkflow` or `workflowUrl` properties.

---

## 14. Named Assertions

> **Source.** Absorbed from the standalone WOS Assertion Gate Library spec (`assertion-library.md`, retired). The `$def`s (`AssertionDefinition`, `AssertionInlineUse`, `AssertionReference`, `AssertionUse`) live in `wos-workflow.schema.json`. Pipeline stages `$ref` `AssertionUse` directly. This section is the normative reference for assertion-type semantics and the cross-document reference protocol.

### 14.1 Assertion Definition

| Property | Type | Required | Description |
|----------|------|----------|-------------|
| `id` | string | REQUIRED | Unique assertion identifier. Referenced by pipelines. |
| `type` | enum | REQUIRED | One of: `source-grounded`, `arithmetic`, `range`, `consistency`, `format`, `cross-document`, `temporal`. |
| `expression` | string (FEL) | OPTIONAL | FEL expression defining the assertion constraint. |
| `fields` | array of string | OPTIONAL | Fields subject to this assertion. |
| `description` | string | REQUIRED | Human-readable description of what this assertion checks. |
| `rejectionPolicy` | enum | OPTIONAL | Default rejection policy: `retryWithCorrections`, `escalateToSupervisor`, `holdPendingData`, `failWithExplanation`. |

### 14.2 Usage

Pipelines reference library assertions by `id`. The pipeline stage inherits the assertion's type, expression, fields, and rejection policy unless overridden at the stage level.

### 14.3 Cross-Document Reference Protocol

Pipeline stages carry authority to *use* an assertion at a given point via two shapes expressed through `AssertionUse` (a `oneOf` over `AssertionInlineUse` and `AssertionReference`):

**Inline form:**
```json
{
  "type": "arithmetic",
  "description": "Totals sum cleanly",
  "expression": "totalIncome = wageIncome + investmentIncome",
  "assertionId": "totalIncomeArithmetic"
}
```

**Reference form:**
```json
{
  "assertionRef": "https://agency.gov/assertion-libraries/income-verification#totalIncomeArithmetic"
}
```

The two forms are mutually exclusive at the schema layer. Once `assertionRef` resolves, processors MUST treat the reference identically to a locally-declared inline body with the same fields.

`assertionId` on an inline `AssertionInlineUse` body names the assertion for audit-log stability across inline↔reference rewrites. It does NOT imply a library lookup. An inline body bearing `assertionId: X` is not required to correspond to any library entry; the processor MUST NOT treat an inline `assertionId` as a pointer into the library set.

#### 14.3.1 Resolution Semantics

Resolution happens **at load time**, before any pipeline execution begins:

1. **Source of truth.** The referenced body is drawn from the configured library map whose `url` matches the authority + path portion of `assertionRef`, and whose named assertion `id` equals the key encoded in the reference URI.
2. **Unresolvable reference.** If no configured library matches, the processor MUST reject the document as a **configuration error** at load time. Lazy resolution at pipeline execution is forbidden.
3. **Conflicting `id` values.** If two configured libraries declare the same `id`, the processor MUST reject the configuration as an error.
4. **Self-declared `assertionId`.** If the referenced assertion body carries its own `assertionId`, that value MUST equal the `id` under which the library published the entry. Mismatch is a configuration error.

#### 14.3.2 Override Precedence

Inline bodies and library references MUST NOT be combined on the same item. Schema enforces this via `oneOf` on `AssertionUse` plus `additionalProperties: false` on each branch. Authors who need a variant MUST either publish a new library entry with a distinct `id` or inline the full body.

#### 14.3.3 Lint Follow-up

Lint rule **G-064 `assertion-library-resolution`** checks that: (a) every `assertionRef` URI resolves against the configured library set, (b) no two configured libraries declare colliding `id` values, and (c) when an `assertionRef` resolves to a library body that carries its own `assertionId`, that value MUST match the library `id`.

---

## 15. Appeal Routing

> **Canonical location.** Due process is embedded at `governance.dueProcess` in `schemas/wos-workflow.schema.json`. The former standalone Due Process Config document is retired. Notification templates live at `notifications.templates` in a `$wosDelivery` sidecar (Delivery §3).

### 15.1 Due Process Fields

The `DueProcess` object admits `scope`, `adverseDecisionPolicy` and `execution` (the selected native due-process profile), plus `x-` extensions. Appeal configuration belongs at `governance.dueProcess.adverseDecisionPolicy.appealMechanism`.

The historical `explanationTemplates`, `appealRouting`, and `continuationPolicies` collections are not fields of the canonical schema. Authors MUST NOT place them in `governance.dueProcess` or invent a retired sidecar to carry them.

### 15.2 Appeal Mechanism

`AppealMechanism` admits `enabled`, `appealWindow`, `reviewerConstraint`, `reviewerRoles`, `continuationOfServices`, `continuationPolicyRef`, and `continuationScope`, plus `x-` extensions. `reviewerConstraint` is required and selects `independentFromOriginal`, `differentUnit`, `differentAgency`, or `externalPanel`; see §3.5. Continuation declarations retain the requirements and capability limits in §3.6. A structurally admitted declaration does not establish runtime support for reviewer routing or continuation.

---

## References

### Normative References

- [WOS Kernel] Formspec Working Group, "WOS Kernel Specification v1.0".
- [Formspec Core] Formspec Working Group, "Formspec Core Specification v1.0".
- [Screener] Formspec Working Group, "Formspec Screener Specification v1.0".
- [Mapping] Formspec Working Group, "Formspec Mapping DSL Specification v1.0".

### Informative References

- State v. Loomis, 881 N.W.2d 749 (Wis. 2016).
- Houston Federation of Teachers v. Houston ISD, 251 F. Supp. 3d 1168 (S.D. Tex. 2017).
- Administrative Procedure Act (APA), 5 U.S.C. 551-559.
- Equal Credit Opportunity Act (ECOA) Regulation B, 12 C.F.R. Part 1002.
- OMB Memorandum M-24-10, "Advancing Governance, Innovation, and Risk Management for Agency Use of Artificial Intelligence", March 2024.
- EU AI Act, Regulation (EU) 2024/1689.
- Vaccaro, M. et al., "When combinations of humans and AI are useful: A systematic review and meta-analysis", Nature Human Behaviour, 2024.
- Bucinca, Z. et al., "To trust or to think: Cognitive forcing functions can reduce overreliance on AI in AI-assisted decision-making", CSCW, 2021.
- Li, B. et al., "Calibrated confidence in AI decision-making", 2024.
- OpenFisca, "Open Source Platform for Tax and Benefit Systems", <https://openfisca.org>.
