"""Schema tests for WOS multi-round review memos, single-subject reopens, and filtered exports (fs-ufdf)."""
import pytest

from .test_wos_api_schema_discipline import (
    API_SCHEMA_DIR,
    api_referencing_registry,
    load_schema,
    validator_for_api_def,
)

SCHEMA = load_schema(API_SCHEMA_DIR / "review-memos.schema.json")
REGISTRY = api_referencing_registry()

FINDING_VALIDATOR = validator_for_api_def(SCHEMA, "ReviewFinding", REGISTRY)
CREATE_FINDING_VALIDATOR = validator_for_api_def(SCHEMA, "CreateReviewFindingRequest", REGISTRY)
APPEND_ENTRY_VALIDATOR = validator_for_api_def(SCHEMA, "AppendReviewEntryRequest", REGISTRY)
RESOLVE_FINDING_VALIDATOR = validator_for_api_def(SCHEMA, "ResolveReviewFindingRequest", REGISTRY)
REOPEN_VALIDATOR = validator_for_api_def(SCHEMA, "SubjectReopenRecord", REGISTRY)
CREATE_REOPEN_VALIDATOR = validator_for_api_def(SCHEMA, "CreateSubjectReopenRequest", REGISTRY)
RECORD_AMENDMENT_VALIDATOR = validator_for_api_def(SCHEMA, "RecordSubjectAmendmentRequest", REGISTRY)
EXPORT_REQ_VALIDATOR = validator_for_api_def(
    SCHEMA, "FilteredSubjectReviewExportRequest", REGISTRY
)
EXPORT_RESP_VALIDATOR = validator_for_api_def(
    SCHEMA, "FilteredSubjectReviewExportResponse", REGISTRY
)

VALID_HASH = "sha256:" + "a" * 64
VALID_HASH_2 = "sha256:" + "b" * 64
VALID_SUBJECT = {
    "id": "0" * 64,
    "type": "urn:example:subject:org-period",
    "keys": [
        {"key": "org_id", "dataType": "string", "stringValue": "org-b"},
        {"key": "period", "dataType": "integer", "integerValue": 2025},
    ],
}


@pytest.mark.parametrize("status", ["open", "closed", "after-action-recommended"])
def test_finding_statuses_and_multi_round_entries_validate(status):
    FINDING_VALIDATOR.validate(
        {
            "findingId": "finding-001",
            "caseLedgerId": "urn:wos:example_case_01jqrpd32jf8xtx9qxkkv3rqsc",
            "responseId": "resp_01j9example0000000000000001",
            "responseHash": VALID_HASH,
            "subject": VALID_SUBJECT,
            "itemPath": "/sectionA/totalAmount",
            "itemLabel": "Section A Total",
            "status": status,
            "currentRound": 2,
            "maxRounds": 3,
            "createdAt": "2026-12-03T12:00:00Z",
            "updatedAt": "2026-12-03T12:30:00Z",
            "createdBy": "actor:human:reviewer-1",
            "entries": [
                {
                    "entryId": "entry-1",
                    "round": 1,
                    "entryKind": "action-required",
                    "body": "Clarify variance against baseline.",
                    "authorRef": "actor:human:reviewer-1",
                    "recordedAt": "2026-12-03T12:00:00Z",
                },
                {
                    "entryId": "entry-2",
                    "round": 1,
                    "entryKind": "respondent-response",
                    "body": "Updated explanation provided with amended filing.",
                    "authorRef": "actor:human:respondent-1",
                    "recordedAt": "2026-12-03T12:15:00Z",
                    "amendedResponseId": "resp_01j9example0000000000000002",
                    "amendedResponseHash": VALID_HASH_2,
                },
                {
                    "entryId": "entry-3",
                    "round": 2,
                    "entryKind": "reviewer-follow-up",
                    "body": "Confirm allocation schedule matches total.",
                    "authorRef": "actor:human:reviewer-1",
                    "recordedAt": "2026-12-03T12:30:00Z",
                },
            ],
        }
    )


def test_create_finding_requires_json_pointer_and_closed_object():
    CREATE_FINDING_VALIDATOR.validate(
        {
            "responseId": "resp-1",
            "responseHash": VALID_HASH,
            "itemPath": "/summary/total",
            "body": "Verify supporting calculation.",
        }
    )
    assert not CREATE_FINDING_VALIDATOR.is_valid(
        {
            "responseId": "resp-1",
            "responseHash": VALID_HASH,
            "itemPath": "summary.total",
            "body": "Missing leading slash.",
        }
    )
    assert not CREATE_FINDING_VALIDATOR.is_valid(
        {
            "responseId": "resp-1",
            "responseHash": VALID_HASH,
            "itemPath": "/summary/total",
            "body": "Extra key forbidden.",
            "extra": True,
        }
    )


def test_append_entry_and_resolve_reject_invalid_kinds():
    APPEND_ENTRY_VALIDATOR.validate(
        {
            "entryKind": "respondent-response",
            "body": "Clarification provided.",
        }
    )
    assert not APPEND_ENTRY_VALIDATOR.is_valid(
        {
            "entryKind": "resolution",
            "body": "Must use resolve endpoint.",
        }
    )
    RESOLVE_FINDING_VALIDATOR.validate(
        {
            "status": "after-action-recommended",
            "body": "Accepted with advisory follow-up for next cycle.",
        }
    )
    assert not RESOLVE_FINDING_VALIDATOR.is_valid(
        {
            "status": "dismissed",
            "body": "Not a canonical status.",
        }
    )


@pytest.mark.parametrize("status", ["open", "amended", "completed"])
def test_subject_reopen_and_filtered_export_validate(status):
    reopen = {
        "reopenId": "reopen-001",
        "caseLedgerId": "urn:wos:example_case_01jqrpd32jf8xtx9qxkkv3rqsc",
        "subject": VALID_SUBJECT,
        "originalResponseId": "resp-child-b",
        "originalResponseHash": VALID_HASH,
        "outcomeUri": "https://example.org/outcomes/reopened",
        "reason": "Isolate single subject amendment.",
        "status": status,
        "reopenedAt": "2026-12-03T12:10:00Z",
        "reopenedBy": "actor:human:reviewer-1",
    }
    REOPEN_VALIDATOR.validate(reopen)
    CREATE_REOPEN_VALIDATOR.validate(
        {
            "subject": VALID_SUBJECT,
            "responseId": "resp-child-b",
            "responseHash": VALID_HASH,
            "reason": "Isolate single subject amendment.",
        }
    )
    RECORD_AMENDMENT_VALIDATOR.validate(
        {
            "amendedResponseId": "resp-child-b-v2",
            "amendedResponseHash": VALID_HASH_2,
        }
    )
    EXPORT_REQ_VALIDATOR.validate(
        {
            "subject": VALID_SUBJECT,
            "includeDispositions": True,
            "includeFindings": True,
            "includeReopens": True,
            "includeCanonicalResponse": False,
        }
    )
    EXPORT_RESP_VALIDATOR.validate(
        {
            "caseLedgerId": "urn:wos:example_case_01jqrpd32jf8xtx9qxkkv3rqsc",
            "subject": VALID_SUBJECT,
            "exportedAt": "2026-12-03T12:20:00Z",
            "exportDigest": VALID_HASH_2,
            "siblingIsolationVerified": True,
            "filings": [],
            "dispositions": [],
            "findings": [],
            "reopens": [reopen],
            "canonicalResponses": [],
        }
    )
    assert not EXPORT_RESP_VALIDATOR.is_valid(
        {
            "caseLedgerId": "urn:wos:example_case_01jqrpd32jf8xtx9qxkkv3rqsc",
            "subject": VALID_SUBJECT,
            "exportedAt": "2026-12-03T12:20:00Z",
            "exportDigest": VALID_HASH_2,
            "siblingIsolationVerified": True,
            "filings": [],
            "dispositions": [],
            "findings": [],
            "reopens": [],
            "canonicalResponses": [],
            "siblingCount": 2,
        }
    )
