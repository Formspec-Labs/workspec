# WOS Public API Notification

**Status:** Implemented
**Schema:** [`api/notification.schema.json`](../../schemas/api/notification.schema.json)
**Schema ID:** `https://schemas.formspec.io/wos-api/notification/v1`
**OpenAPI:** [`wos-public-api.openapi.json`](../../api/wos-public-api.openapi.json)

## Purpose

Notifications are user-scoped read-model entries derived from governed workflow events. They are not authoritative audit records and do not replace provenance, correspondence, or delivery-template records.

## Resource Shape

`Notification` uses stable WOS resource URNs and closed public vocabularies with vendor-extension seams.

Required fields:

- `id`: notification URN.
- `type`: notification event family.
- `severity`: `info`, `success`, `warning`, or `critical`.
- `status`: `unread`, `read`, `archived`, or `dismissed`.
- `source`: producer family.
- `title`: short headline.
- `body`: display body.
- `createdAt`: UTC RFC 3339 creation timestamp.

Optional fields are omitted when absent:

- `readAt`
- `expiresAt`, including the literal `never` for non-expiring notifications.
- `actorRef`
- `processId`
- `taskId`
- `bundleId` — REQUIRED on the retained `bundle-completed` arm; see its current emission status below. The closed discriminated union preserves this conditional requirement (ADR 0082 D-11).
- `action`
- `delivery` — optional durable outbox delivery status projection (`NotificationDeliveryStatus`) on `StandardNotification`, exposing truthful delivery state (`queued`, `in-progress`, `retrying`, `delivered`, `failed`, `suppressed`), channel, attempt count, retry schedule, and redacted failure visibility.

`action.kind` is a closed action family with `x-<vendor>-...` extension support. Resource-opening actions use `resourceId`; external-link actions use `href`.

## Bundle-completion seam

The schema retains the `bundle-completed` arm and its required `bundleId`, but the current server does not emit this arm. It names a retired case-export resource, not the loaded-workflow catalog returned by `GET /api/v1/bundles`. Current case exports use completion exports (`completion-exports.schema.json`, ADR 0164); this specification does not define a new completion notification producer or download route.

## NotificationType Taxonomy

The `type` field is a closed-with-vendor-extension family; vendor extensions use the `^x-[a-z]+-` pattern.

| Literal | Semantics | Recommended severity |
|---|---|---|
| `bundle-completed` | Retained arm for the retired case-export resource; not emitted by the current server. | Not currently emitted. |
| `adverse-decision` | A governed determination was reached that denies, reduces, or otherwise adversely affects a claimed benefit, right, or access — triggers procedural-review and appeal-path awareness. Emitted under governance §S10.3 escalation when an adverse outcome renders. | `critical` |
| `appeal-filed` | An interested party has initiated a formal appeal against a prior adverse determination. Emitted to the adjudication authority and any registered observers; carries `processId` of the appeal case and `actorRef` of the appellant. | `critical` |
| `filing-submitted` | A filing response was accepted and entered into workflow review. Emitted via durable outbox to authorized submitters, staff, or assigned reviewers. | `info` |
| `filing-returned` | A submitted filing was returned during review for revision or follow-up action. Emitted via durable outbox to authorized submitters and workflow participants. | `warning` |
| `filing-accepted` | A submitted filing reached an accepted review disposition. Emitted via durable outbox to authorized submitters and workflow participants. | `success` |
| `filing-reopened` | A previously accepted or closed filing was reopened for amendment or further review. Emitted via durable outbox to authorized submitters and reviewers. | `warning` |
| `official-designated` | A governance official or workflow delegate was designated or updated. Emitted via durable outbox to the designated actor and authorized workflow staff. | `info` |

`adverse-decision` enables case-portal UI to surface the "your application was denied / your benefit was reduced" feed item with deep-link to the determination and appeal instructions. `appeal-filed` enables the original adjudicator and oversight dashboard to surface pending-appeal state inline. The `filing-*` and `official-designated` literals eliminate silent status black holes across filing submission, review disposition transitions, and governance authority changes.

## Endpoints

The public notification feed endpoints are:

- `GET /api/v1/notifications`
- `GET /api/v1/notifications/unread-count`
- `POST /api/v1/notifications/{id}/read`

`GET /api/v1/notifications` accepts `NotificationFeedOptions`: `includeRead`, `cursor`, and `limit`. It returns `NotificationPage`, which uses `items`, optional `cursor`, and `hasMore`.

`GET /api/v1/notifications/unread-count` returns `UnreadCountResponse` with `count` and `asOf`.

`POST /api/v1/notifications/{id}/read` accepts optional `MarkNotificationReadRequest.readAt`. The server may replace client time with server receipt time. Mark-read is idempotent for the visible read model. `Idempotency-Key` REQUIRED per ADR 0082 D-16 (the status flip is an externally-visible side effect — it changes the unread count and the per-user feed state).

## Staff task assignment

The reference server retains an assignment notification in the same transaction as a new native human task creation record. The notification keeps the event time and exact assignee. Existing history is left as recorded when the store is installed. The staff feed requires the selected staff case-read authority, the same current assignee, and a current `task.notify` allow. The assignment is the recipient selection. Case ownership or access to another task does not admit the notification. A submitted task remains visible to its authorized recipient without an open-task action.

Read acknowledgment records the server's first read time. Reusing the same request key for the same recipient and item preserves that time. Reusing the key for another visible item conflicts. A recipient that loses access can no longer list, count or mark the item.

## Durable Outbox Lifecycle Emission & Delivery Status

Lifecycle notifications (`filing-submitted`, `filing-returned`, `filing-accepted`, `filing-reopened`, `official-designated`) MUST be persisted as durable, scope-bound outbox records keyed by a deterministic `(scope, dedupeKey)` pair so retries or repeated transition replays never enqueue duplicate deliveries.

Each durable lifecycle notification exposes truthful delivery status through `StandardNotification.delivery` (`NotificationDeliveryStatus`):

- `state`: `queued` (persisted awaiting first attempt), `in-progress` (currently leased for dispatch), `retrying` (prior attempt failed transiently; scheduled for retry at `nextAttemptAt`), `delivered` (transport accepted or in-app feed committed), `failed` (permanent failure or retry budget exhausted; `lastError` carries a safe diagnostic summary), or `suppressed` (withheld at send time because recipient authority was revoked or cross-scope).
- `channel`: `in-app`, `email`, `sms`, or `push`.
- `attemptCount`: non-negative count of completed delivery attempts.
- `outboxJobId`, `lastAttemptAt`, `nextAttemptAt`, `deliveredAt`, `lastError`: optional truthful operational fields; `lastError` MUST NOT leak credentials, raw tokens, or cross-scope identifiers.

## Send-Time Authorization

Task and lifecycle notifications and feed deliveries MUST re-evaluate current recipient authority through the shared authorization coordinator (`task.notify` or scope eligibility for workflow-level governance events) immediately before sending or listing. Revoked, unauthorized, or cross-scope recipients and indeterminate coordinator outcomes receive zero notification content and zero leaked task, process, response, or case identifiers. Stale connection state or prior recipient lists MUST NOT substitute for a fresh send-time decision.

## Non-Goals

The notification feed does not define outbound correspondence, delivery-template rendering, durable audit evidence, or cross-case reporting. Those domains get separate `schemas/api/*.schema.json` files and `specs/api/*.md` specs.
