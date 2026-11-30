# Verification receipt production, custody, and failure codes

**Status:** Ratified  
**Ticket:** fs-i5j7 (T4-SIG-RECEIPT-SHAPE-001)

## 1. Receipt and signing

The Formspec [VerificationReceipt schema](../../../formspec/schemas/verification-receipt.schema.json) defines the receipt body persisted in `AuthoredSignature.verificationReceipt`. Its required fields are `result`, `method`, `methodRegistryVersion`, `adapter`, `key`, and `verifiedAt`. It can include `context` and `receiptBytes`. The body describes the primitive verification result. The receipt signer is identified by the COSE key identifier, while the body's `key` identifies the key used to verify the original signature.

For production issuance under [ADR 0111](../../../thoughts/archive/adr/0111-formspec-receipt-signing-posture.md), a deployment-class `ReceiptSigningKey` MUST be distinct from the `ResponseSigningKey` and the `SubstrateSigningKey`. Browser WebCrypto can verify receipts. Production receipt signing uses the deployment's `ReceiptSigner`. Trellis admission consumes the verified substrate proof under [ADR 0110](../../../thoughts/archive/adr/0110-formspec-trellis-signature-substrate-bridge.md).

The signer and verifier MUST use the `integrity-signature` canonical preimage helper with the Formspec domain, as selected by the Formspec Ring adapter. JCS is the JSON Canonicalization Scheme (RFC 8785).

```text
UTF8("formspec.verification.receipt.v1") || 0x00 || JCS(receipt without receiptBytes)
```

`receiptBytes` is standard base64 of the returned COSE_Sign1 bytes. The COSE payload slot is null. The verifier supplies the canonical preimage as the detached payload in the COSE signature check. The protected header is the three-entry map from [ADR 0109](../../../thoughts/archive/adr/0109-stack-protected-header-dispatch-consolidation.md), with algorithm (label `1`), key identifier (label `4`), and the receipt-signing method URI (label `-65540`). Receipt methods use the `urn:formspec:receipt-method:` namespace.

The [Posture Declaration](../../../thoughts/archive/adr/0090-stack-posture-declaration-object.md) sets `receiptSigningRequired`. Admission MUST refuse when that posture requires a receipt and the receipt is missing, unsigned, or fails verification. When a signer is configured for issuance, any signing failure, timeout, unavailable key, or failure to produce the required bytes MUST surface as `VerifierError::Internal` and stop issuance and admission. An unsigned verification result is available only from a verifier-only path where the posture permits it.

## 2. Certificate and user-content attestation

A user-content attestation (UCA) is the Trellis `trellis.user-content-attestation.v1` record defined in [Trellis Core](../../../trellis/specs/trellis-core.md). In a Formspec signing flow requiring UCA corroboration, the verifier MUST resolve and verify the anchored UCA and check that it corroborates the exact Formspec `signatureValue` bytes for the same signing act. The response proof hash and `signedPayload.digest` remain separate commitments and MUST be checked independently.

Under [Trellis ADR 0007 as amended by ADR 0090](../../../trellis/thoughts/adr/0007-certificate-of-completion-composition.md), the certificate's signature-event entry is the authoritative certificate placement. For a receipt-bearing act, that entry MUST carry the exact issued COSE_Sign1 receipt bytes alongside the signing-event and UCA references. The bytes MUST equal the decoded `receiptBytes` from the canonical receipt body resolved for that same act. The offline export MUST make the body available through the exact signed Response proof bound to that entry, so the verifier can reconstruct the detached preimage without network access. A verifier MUST reject missing or ambiguous required references, mismatched bindings, and divergent receipt bytes. The deployment receipt signature, the original signature, and UCA corroboration are each verified under their respective trust rules.

The existing certificate catalog, `065-certificates-of-completion.cbor`, is derived from certificate events and bound to the export manifest per Trellis Core §18 and §19. Rendered certificates report the verifier's findings for the bound entries. The anchored signature-event entry supplies the receipt bytes for certificate verification.

## 3. Verifier failure codes

These codes classify failures for WOS admission and relying-party proof reports. They are distinct from the Formspec receipt's three `result` values (`verified`, `failed`, `unsupported`) and the existing WOS `SignatureAdmissionFailed` reason vocabulary. A failing primitive, binding, or policy check blocks admission under the declared posture. An advisory is permitted only when the governing policy permits the observed condition. When several checks fail, report each failure the available evidence supports. Preserve the original typed error or finding as diagnostic detail.

| Code | Severity | Condition |
| --- | --- | --- |
| `SIGNATURE_MALFORMED` | fatal | The authored signature cannot be decoded under its declared method. |
| `SIGNATURE_CRYPTOGRAPHICALLY_INVALID` | fatal | The authored signature fails the primitive verification check. |
| `DIGEST_PAYLOAD_MISMATCH` | fatal | The recomputed signed payload digest or response proof hash differs from its bound value. Identify which commitment failed. |
| `METHOD_UNREGISTERED` | error | The declared method has no entry in the applicable registry version. |
| `ALGORITHM_UNSUPPORTED` | error | The registered method cannot be verified by the configured adapter. |
| `ALGORITHM_DISALLOWED` | error | The declared posture excludes the method or algorithm. |
| `KEY_REFERENCE_UNSUPPORTED` | error | The configured resolver cannot interpret the key reference. |
| `KEY_NOT_FOUND` | error | The key cannot be resolved from the applicable trusted material. |
| `KEY_NOT_YET_VALID` | fatal | The key's validity interval has not started at the applicable signing time. |
| `KEY_EXPIRED` | fatal | The signing time falls after the key's validity interval. |
| `KEY_REVOKED` | fatal | The key was revoked at the applicable signing time. |
| `ASSURANCE_FLOOR_NOT_MET` | error | Evidence falls below the declared assurance floor. |
| `ROLE_MISMATCH` | error | The verified actor lacks the required workflow role. |
| `INTENT_REJECTED` | error | The signing intent fails the workflow or posture requirement. |
| `CLOCK_SKEW_EXCEEDED` | error | The timestamp exceeds the tolerance in the applicable policy. |
| `EVIDENCE_MISSING` | error | Required signature, proof, registry, or trust evidence is unavailable. |
| `EVIDENCE_DIVERGENCE` | fatal | Signed and active evidence or independently verified outcomes disagree. |
| `RECEIPT_MISSING` | error | The posture requires the receipt body or its signed bytes and they are absent. |
| `RECEIPT_MALFORMED` | fatal | The receipt body or its COSE structure violates the applicable shape. |
| `RECEIPT_SIGNATURE_INVALID` | fatal | The receipt fails cryptographic verification with the reconstructed Formspec preimage. |
| `RECEIPT_BINDING_MISMATCH` | fatal | Receipt bytes, result, key class, or references disagree with the verified signing act or certificate row. |
| `UCA_MISSING` | error | Required UCA evidence cannot be resolved uniquely. |
| `UCA_CORROBORATION_FAILED` | fatal | Resolved UCA proof fails verification or fails to corroborate the original signature bytes. |
| `ADAPTER_UNAVAILABLE` | error | The required verifier or key resolver is unavailable. |
| `SIGNER_FAILURE` | error | Required receipt issuance failed. The verifier returns `VerifierError::Internal`. |
| `VERIFIER_INTERNAL` | error | The verifier failed internally before producing a defensible result. |

Map `InvalidCoseEncoding`, `VerificationFailed`, `UnsupportedKeyRef`, and `MethodUnsupported` from `integrity-signature::VerifierError` to `SIGNATURE_MALFORMED`, `SIGNATURE_CRYPTOGRAPHICALLY_INVALID`, `KEY_REFERENCE_UNSUPPORTED`, and `ALGORITHM_UNSUPPORTED` respectively when checking an authored signature. Use typed registry, resolver, and posture evidence when available to distinguish the more specific causes. Classify `KeyResolution` as `KEY_NOT_FOUND` when the trusted key is unresolved and `ADAPTER_UNAVAILABLE` when the resolver is unavailable. Classify `Internal` by the failing operation so a `ReceiptSignerError` surfaces as `SIGNER_FAILURE`.

## 4. Bundle 007 conformance

Bundle 007 MUST carry a real signed Response and detached `verification-receipt.cose` bytes. Its WOS affirmation, Trellis append, and exported certificate MUST preserve the same receipt bytes for the same act. The offline replay MUST verify the original signature, the receipt, the anchored UCA, the bound certificate, and response hash equality, and MUST refuse tampered bytes and incorrect references. The receipt issuance and certificate custody implementations are tracked in fs-m4v5 and fs-p92r.
