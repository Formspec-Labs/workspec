"""Localized adverse notice selection keeps the single-template form valid."""

from tests.schemas.conftest import validator_for_def


def test_adverse_notice_template_selection():
    validator = validator_for_def("AdverseDecisionPolicy")
    legacy = {"noticeRequired": True, "noticeTemplateKey": "denial"}
    assert validator.is_valid(legacy)
    localized = {
        "caseStatePointer": "/preferredLanguage",
        "templatesByLanguage": {"en": {"locale": "en-US", "templateKey": "denialEn"}},
    }
    assert validator.is_valid({"noticeRequired": True, "noticeLocaleSelection": localized})
    assert not validator.is_valid({**legacy, "noticeLocaleSelection": localized})
    assert not validator.is_valid({"noticeRequired": True})
    for malformed in (
        {**localized, "caseStatePointer": "preferredLanguage"},
        {**localized, "templatesByLanguage": {}},
        {**localized, "templatesByLanguage": {"en": {"locale": "en-US"}}},
    ):
        assert not validator.is_valid({"noticeRequired": True, "noticeLocaleSelection": malformed})
