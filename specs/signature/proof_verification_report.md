# Proof verification report

**Status:** Ratified  
**Ticket:** fs-4ath (T4-PROOF-REPORT-001)

`ProofVerificationReport` is the JSON output of an offline proof verifier
and the input to a Certificate of Completion renderer. The
[JSON Schema](../../../trellis/specs/proof-verification-report.schema.json)
and the Rust types in `trellis_verify_wos::proof_report` define the same
fields. Field names use camel case. Verdict and severity values use lower
snake case. Producers identify their own engine, version, and assurance
tier. The report describes the checks the named producer executed.

## 1. Evidence and repeatability

A report identifies its source package, verified scope, producer, and
generation time. Trellis derives `reportId` from the SHA-256 of the input
archive and `generatedAt` from its verified signed manifest. The same
archive bytes, verifier version, and trust inputs produce the same report.
If source evidence cannot be authenticated, `caseId`, `generatedAt`, and
`ledgerVerification` can be null. The ledger summary identifies the
stream, number of events checked, and verified Merkle root.
`rootAnchored` records proof of the root through that producer's verified
checkpoint binding.

`signingActs` lists the signing acts the producer examined. Each row
identifies the source act and reports the signer, role, algorithm, key,
timestamp, intent, and payload digest where those facts were available.
`signatureValid` and `digestMatchesPayload` are independent check outcomes.
Use null for an outcome the producer could not establish. Where they
apply, `responseHash` and `signedPayload.digest` MUST each be checked
against their own inputs. A recorded primitive result or a Trellis
envelope signature alone cannot establish either check for an original
Formspec signature.

`custodyReceipts` reports the receipt identifier, signer class, issuance
time, and signature verification result where available. A receipt with
signed bytes requires verification under the receipt-signing rules in
[verification receipt shape](verification_receipt_shape.md). Use null for
an unchecked receipt signature. An empty list supplies no receipt proof.
A producer MUST report incomplete evidence when a required check cannot
be performed. Summary counts reflect the returned rows, and the valid
counts include only rows with affirmative verification results.

## 2. Verdict and findings

| Verdict | Meaning |
| --- | --- |
| `invalid` | A required check failed, including a malformed package, cryptographic failure, broken binding, or policy refusal. |
| `incomplete` | A required check could not be completed because evidence or applicable trust inputs were unavailable. |
| `advisory_findings` | Required checks passed and non-blocking findings remain. |
| `valid` | Required checks passed and no findings remain. |

`fatal` findings invalidate the proof. `error` findings block a passing
verdict. `warning` and `advisory` findings are non-blocking when the
reported checks permit them. An authenticated package can still carry
unchecked or unreadable evidence. Its findings MUST identify the
checks that remain incomplete. If both a failure and missing evidence
are established, report `invalid`.

## 3. Certificate consumption

A renderer MUST require a passing report before presenting a passing
Certificate of Completion. A passing report has verdict `valid` or
`advisory_findings`, consistent summary counts, verified ledger continuity,
and no fatal or error findings. A renderer MUST show the producer,
verified Merkle root, and signing-act algorithms and timestamps it can
establish. When presenting a failure report, it MUST show the blocking
findings.

Trellis also returns an already bound HTML artifact for archival
inspection. Its accompanying `ProofVerificationReport` governs any
passing claim. Certificate operator trust, retained content, and the
original signing act require their applicable checks before the report
can support such a claim.
