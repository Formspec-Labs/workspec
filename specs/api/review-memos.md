# WOS Public API Review Memos and Per-Subject Reopen Isolation

**Status:** Draft
**Schema:** [`api/review-memos.schema.json`](../../schemas/api/review-memos.schema.json)
**Schema ID:** `https://schemas.formspec.io/wos-api/review-memos/v1`

## Purpose

This contract defines a strictly domain-neutral, schema-driven API for:

1. **Multi-round, per-item review memo finding threads** (`Action Required` -> `Respondent Response` -> follow-up rounds -> `Open` / `Closed` / `After Action Recommended`) anchored over immutable filed Responses (`{responseId, responseHash}`) under ADR 0170 and ADR 0172.
2. **Isolated single-child-subject reopen and amendment linkage**, enabling authorized reviewers to reopen one specific child subject's pinned filing without holding back, mutating, or disclosing compliant sibling subjects.
3. **Filtered per-subject review exports**, allowing authorized callers to export verified filings, review dispositions, finding threads, reopen records, and optional canonical Responses strictly scoped to one exact subject with zero sibling disclosure.

All terminology, role entitlements, and disposition outcome URIs are deployment-configured through the shared OpenFGA + Cedar authorization coordinator and `ReviewDispositionConfig`. Servers MUST NOT hard-code program- or domain-specific nouns, outcome URIs, or role labels.

## Exported Models

All models live in [`api/review-memos.schema.json`](../../schemas/api/review-memos.schema.json) (`https://schemas.formspec.io/wos-api/review-memos/v1`) and are closed (`additionalProperties: false`):

- `ReviewFindingStatus`: closed enum of finding lifecycle states (`open`, `closed`, `after-action-recommended`).
- `ReviewFindingEntryKind`: closed enum of threaded round entry kinds (`action-required`, `respondent-response`, `reviewer-follow-up`, `resolution`).
- `ReviewFindingEntry`: immutable chronological thread entry (`entryId`, `round`, `entryKind`, `body`, `authorRef`, `recordedAt`, optional `amendedResponseId`, optional `amendedResponseHash`, optional `provenanceRecordRef`).
- `ReviewFinding`: one item-level review finding thread anchored to an exact immutable filing (`findingId`, `caseLedgerId`, `responseId`, `responseHash`, optional `subject`, `itemPath`, optional `itemLabel`, `status`, `currentRound`, optional `maxRounds`, `createdAt`, `updatedAt`, `createdBy`, optional `resolvedAt`, optional `resolvedBy`, `entries`).
- `CaseReviewMemoResponse`: case-scoped listing of verified review findings (`caseLedgerId`, `parentResponseId`, `parentResponseHash`, `findings`).
- `CreateReviewFindingRequest`: opens a new Round 1 `action-required` finding against a verified immutable filing (`responseId`, `responseHash`, optional `subject`, `itemPath`, optional `itemLabel`, `body`, optional `maxRounds`).
- `AppendReviewEntryRequest`: appends a `respondent-response`, `reviewer-follow-up`, or `action-required` follow-up entry to an open finding (`entryKind`, `body`, optional `amendedResponseId`, optional `amendedResponseHash`).
- `ResolveReviewFindingRequest`: transitions a finding to `closed`, `after-action-recommended`, or `open` with a mandatory rationale (`status`, `body`).
- `SubjectReopenStatus`: closed enum of isolated child-subject reopen lifecycle states (`open`, `amended`, `completed`).
- `SubjectReopenRecord`: verified single-subject reopen record (`reopenId`, `caseLedgerId`, optional `targetCaseLedgerId`, `subject`, `originalResponseId`, `originalResponseHash`, optional `outcomeUri`, `reason`, `status`, `reopenedAt`, `reopenedBy`, optional `amendedResponseId`, optional `amendedResponseHash`, optional `amendedAt`, optional `amendedBy`, optional `provenanceRecordRef`).
- `CaseSubjectReopensResponse`: case-scoped listing of isolated subject reopen records (`caseLedgerId`, `items`).
- `CreateSubjectReopenRequest`: opens an isolated single-subject reopen targeting one exact pinned `{responseId, responseHash}` and `subject` (`subject`, `responseId`, `responseHash`, `reason`, optional `outcomeUri`).
- `RecordSubjectAmendmentRequest`: binds an immutable amended `{amendedResponseId, amendedResponseHash}` to an open single-subject reopen (`amendedResponseId`, `amendedResponseHash`, optional `note`).
- `FilteredSubjectReviewExportRequest`: requests a sibling-isolated review export for one exact `subject` (`subject`, optional `includeDispositions`, optional `includeFindings`, optional `includeReopens`, optional `includeCanonicalResponse`).
- `SubjectExportCanonicalResponse`: one ADR 0170 verified canonical Response included when `includeCanonicalResponse` is true (`responseId`, `responseHash`, `definitionUrl`, `definitionVersion`, optional `acceptedAt`, `canonicalResponse`).
- `FilteredSubjectReviewExportResponse`: filtered per-subject review export bundle (`caseLedgerId`, `subject`, `exportedAt`, `exportDigest`, `siblingIsolationVerified`, `filings`, `dispositions`, `findings`, `reopens`, `canonicalResponses`).

## Endpoints

```
GET  /api/v1/cases/{case_id}/review-memos                             -> CaseReviewMemoResponse
POST /api/v1/cases/{case_id}/review-memos/findings                    -> ReviewFinding (201, Idempotency-Key)
POST /api/v1/cases/{case_id}/review-memos/findings/{finding_id}/entries -> ReviewFinding (200, Idempotency-Key)
POST /api/v1/cases/{case_id}/review-memos/findings/{finding_id}/resolve -> ReviewFinding (200, Idempotency-Key)
GET  /api/v1/cases/{case_id}/subject-reopens                          -> CaseSubjectReopensResponse
POST /api/v1/cases/{case_id}/subject-reopens                          -> SubjectReopenRecord (201, Idempotency-Key)
POST /api/v1/cases/{case_id}/subject-reopens/{reopen_id}/amendment    -> SubjectReopenRecord (200, Idempotency-Key)
POST /api/v1/cases/{case_id}/review-export                            -> FilteredSubjectReviewExportResponse
```

All endpoints set `Cache-Control: no-store`. Write endpoints require an `Idempotency-Key` header and persist tamper-evident signed records on the scoped case provenance ledger so retries are idempotent and audit trails remain verifiable.

## Invariants, Authorization, and Fail-Closed Rules

1. **Authorization before hash or subject inspection**:
   - Read routes (`GET .../review-memos`, `GET .../subject-reopens`, `POST .../review-export`) evaluate `disposition.read` through the shared OpenFGA + Cedar coordinator against `case:<case_id>` BEFORE inspecting `responseHash`, finding identifiers, or child subjects.
   - `POST .../review-export` with `includeCanonicalResponse: true` ALSO requires `task.read` authorization on `case:<case_id>` (and on any matched child case), matching `pinned-records.md`.
   - Write routes (`POST .../findings`, `POST .../entries`, `POST .../resolve`, `POST .../subject-reopens`, `POST .../amendment`) evaluate `case.event.append` through the shared coordinator with the corresponding registered `CaseEventType` (`wos.kernel.note_added`, `wos.governance.amendment_authorized`, `wos.governance.determination_amended`). When a single-subject reopen updates a separate child case ledger, `case.event.append` is also enforced on that child case.
   - Coordinator `Deny` -> `403 Forbidden` (`WOS-1403` with `context.reason_code`). Coordinator `Indeterminate` -> `503 Service Unavailable` (`WOS-1503` with `Retry-After`). Unknown or cross-scope `case_id` -> `404 Not Found` (`WOS-1404`).
2. **ADR 0170 immutable filing verification**:
   - Every finding and subject reopen MUST bind to either the case's own verified filed parent Response OR a child Response explicitly pinned in the parent Response's verified `resolvedInstances[]`.
   - Retained immutable Response bytes are re-verified via `original_response().handoff_hash()`. Mismatched `responseHash` or corrupted retained bytes fail closed with `409 Conflict` (`WOS-1409`).
3. **`best-and-final` and `closed-without-acceptance` lock enforcement**:
   - When the target filing `{responseId, responseHash}` currently has canonical disposition `best-and-final` or `closed-without-acceptance`, opening new findings, posting new round entries, reopening closed findings, initiating a subject reopen, or recording an amendment MUST fail closed with `409 Conflict` (`WOS-1409`).
4. **Multi-round thread progression**:
   - A newly created finding starts at `currentRound: 1` with `status: "open"` and a Round 1 `action-required` entry.
   - `respondent-response` entries require `status: "open"` and record against `currentRound`. If `amendedResponseId` is supplied, `amendedResponseHash` MUST also be supplied (and vice versa).
   - `reviewer-follow-up` or subsequent `action-required` entries advance `currentRound` by `1` whenever the current round already has a `respondent-response`; exceeding configured `maxRounds` fails closed with `409 Conflict`.
   - `POST .../resolve` transitions a finding to `closed`, `after-action-recommended`, or back to `open` (if not locked by `best-and-final`), recording a `resolution` entry.
5. **Single-child-subject reopen and sibling isolation**:
   - Reopening a child subject targets strictly that child's `{responseId, responseHash}` and exact `subject` identity. If the child filing has its own scoped WOS case, the `reopened` decision record is appended only to that child case's ledger; sibling cases and the parent filing remain untouched and unblocked.
   - `POST .../review-export` returns ONLY filings, dispositions, findings, reopen records, and optional canonical Responses matching the exact requested `subject`. Sibling subjects, sibling counts, sibling hashes, and parent-wide unrelated findings MUST NOT appear anywhere in the response.
   - `exportDigest` is the deterministic `sha256:` digest over canonical JSON of the exported subject payload, enabling offline verification.
