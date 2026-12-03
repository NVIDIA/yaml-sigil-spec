# YamlSigil v1alpha1 maintenance

- Follow the [repository-wide instructions](../AGENTS.md) for validation,
  attribution, and shared style rules.
- Apply this guidance to the frozen specification and its companions,
  including the [protobuf definitions](../proto/yaml_sigil/v1alpha1/),
  [JSON Schema](../schema/YamlSigilSignature.v1alpha1.schema.json),
  [algorithm profiles](../algorithms/v1alpha1/),
  [conformance fixtures](../conformance/v1alpha1/), and
  [Language Implementation Kit manifest](../implementation-kit/v1alpha1/conformance-manifest.json).
- Preserve this version's contract during editorial edits and path corrections.
  See the [repository freeze rules](../AGENTS.md#frozen-specification-maintenance).

## Document hierarchy

The repository contains **normative** documents at two levels of normativity.
Treat them differently.

### Frozen specification

- **[README](README.md)** — the frozen specification for `YamlSigil.v1alpha1`.
  Contains the glossary, compact artifact examples, format-level rules,
  verifier-state summary, reference index, and the open items still to be
  decided, alongside the normative **Hard Rules Overview** (UTF-8 only, YAML
  1.2 scoped per role, form-appropriate
  structural separation before crypto via the Transcription API — Artifact
  Decomposition for YAML form, `SignedYamlArtifact` outer-envelope decode
  for protobuf form) and a brief enumeration of the Verification API states
  (full definitions live in the companion specification). The README is
  the canonical source for terminology and the format-level rules; for
  the byte-level decomposition algorithm, the Transcription API envelope
  contract, transcoding round-trips, and the verifier API contract,
  consult the hard reference specifications below.

### Hard technical reference specifications

- **[Artifact Decomposition](artifact-decomposition.md)** — normative
  byte-level YAML implementation reference for the
  [Transcription API](transcription-api.md)'s `Decompose` operation.
  Covers encoding requirements, the constrained marker profile, the
  decomposition algorithm, failure modes, and the verifier-API state
  mapping. When in doubt about YAML boundary detection, encoding, the
  marker rule, or YAML decomposition outcomes, this document is
  authoritative.

- **[Base64 Requirements](base64-requirements.md)** — normative
  profile for base64 encoding of the YAML-form `signature` field in
  `YamlSigilSignature.v1alpha1` (URL-safe alphabet, no padding, no
  non-zero trailing bits in the final partial quantum). When in doubt
  about YAML `signature` base64 encode/decode policy, this document is
  authoritative.

- **`proto/yaml_sigil/v1alpha1/yaml_sigil.proto`**
  — normative artifact wire schema for the protobuf form. Defines the
  `SignedYamlArtifact` and `YamlSigilSignature` messages and the
  `Algorithm` enum in package
  `yaml_sigil.v1alpha1`. The strict signature-document
  schema in protobuf form is `v1alpha1.YamlSigilSignature` here. When
  in doubt about the wire shape, message types, field numbers, or
  enum values, the `.proto` file is authoritative. The schema is not
  embedded elsewhere in the repo (this is a deliberate
  single-source-of-truth choice; so [README](README.md) and
  the API design documents link to this file rather than duplicating its
  contents).

- **`schema/YamlSigilSignature.v1alpha1.schema.json`** — the working
  enumeration of the YAML-form strict signature-document shape for
  `YamlSigilSignature.v1alpha1`, written against the IETF JSON Schema
  draft. Normative for the schema *shape* (must stay aligned with the
  protobuf `v1alpha1.YamlSigilSignature` above). **JSON Schema is the
  spec's interim validation formalism** for the YAML form; the
  reasoning is in [README](README.md)'s Implementation Note and in
  [`v1alpha1/schema.md`](schema.md). Mechanizing the alignment
  between the `.proto` and the YAML-form schema (the natural path is
  `protovalidate`) is tracked under Known Deficiencies.

  **Alignment of the two schemas.** The protobuf `v1alpha1.YamlSigilSignature`
  and the YAML `YamlSigilSignature.v1alpha1` JSON Schema are two
  reifications of the same logical schema. **They MUST be kept
  aligned**: a change to one MUST be accompanied by a matching change
  to the other. A formal alignment process (automated checks,
  cross-validation tooling, conformance tests) cannot exist until both
  representations are written by hand first — that is why both are
  written by hand now. Mechanizing the alignment is future work; the
  artifacts have to exist before any process can validate them against
  each other. Edits SHOULD start with the `.proto` representation and
  replicate into the JSON Schema; see
  [`v1alpha1/schema.md`](schema.md). For `alg`, the canonical
  names and the protobuf-prefix convention are pinned in
  [README](README.md)'s "The Signature Document" section.

- **`proto/yaml_sigil/v1alpha1/transcription.proto`**
  — authoritative IDL for the Transcription API surface. Defines
  `TranscriptionService`, request and response messages,
  `TranscriptionForm`, `OuterConformance`, decomposition outcomes, and
  transcriber error enums. When in doubt about the exact transcription
  method shape, field numbers, enum values, or implementor-facing field
  contract, this file is authoritative. The service definition is an API
  contract and code-generation surface; it does not require every
  conforming implementation to expose public gRPC.

- **[Transcription API](transcription-api.md)** — normative
  specification of the Transcription API design model: the abstract
  Artifact, bytes-only Compose/Decompose contracts, YAML and protobuf
  profiles, outer-envelope conformance behavior, structural failure
  mapping, and explicitly named anti-patterns. Exact method, message,
  enum, field, and service-contract shapes live in `transcription.proto`.
  Inner-`YamlSigilSignature` interpretation and inner conformance live
  in `v1alpha1/verification-api.md`, not here.

- **[Transcoding](transcoding.md)** — normative specification of
  YAML ↔ protobuf round-trip behavior as a two-layer orchestration over
  the Transcription API (envelope) and the Verification API
  (signature-carrier interpretation). Covers the round-trip step tables,
  canonical YAML carrier emission, round-trip properties, verification
  path independence, and the open v1 commitment items that block
  byte-identical interop.

- **`proto/yaml_sigil/v1alpha1/signing.proto`**
  — authoritative IDL for the Signing API surface. Defines
  `SigningService`, request and response messages, signer capability
  fields, `OutputForm`, and signer error enums. When in doubt about
  the exact signing method shape, field numbers, enum values, or
  implementor-facing field contract, this file is authoritative.
  The service definition is an API contract and code-generation
  surface; it does not require every conforming implementation to
  expose public gRPC.

- **`proto/yaml_sigil/v1alpha1/verification.proto`**
  — authoritative IDL for the Verification API surface. Defines
  `VerificationService`, request and response messages, verifier
  states, pre-verification result types, invocation-error enums, and
  metadata fields. When in doubt about the exact verification method
  shape, field numbers, enum values, or implementor-facing field
  contract, this file is authoritative. The service definition is an
  API contract and code-generation surface; it does not require every
  conforming implementation to expose public gRPC. In particular,
  `VerifyFromPreVerify` is an in-process/same-instance API concept,
  not a public RPC deployment surface.

- **[Signing API](signing-api.md)** — normative specification of the Signing
  API design model: signer inputs, validation phases, signer-side
  errors, output contract, best-effort YAML 1.2 validation at sign
  time, signing flow, signature-document-is-unsigned-input rule,
  empty payload handling, cross-form independence, and explicit
  signer-side anti-patterns. Exact method, message, enum, field, and
  service-contract shapes live in `signing.proto`.

- **[Verification API](verification-api.md)** — normative specification of the
  Verification API design model: the five distinguishable verifier
  states, invocation-error surface, return contract, reader-side rule,
  stage attribution, cross-form independence, optional pre-verification
  helpers, and explicitly named anti-patterns. Exact method, message,
  enum, field, and service-contract shapes live in `verification.proto`.
  Used for both YAML and protobuf forms via the
  [Transcription API](transcription-api.md)'s `Decompose` outcomes.

- **[`algorithms/v1alpha1/01-ED25519_PUREEDDSA_RAW_RS64_CANONICAL.md`](../algorithms/v1alpha1/01-ED25519_PUREEDDSA_RAW_RS64_CANONICAL.md)**
  — normative specification of the
  `ED25519_PUREEDDSA_RAW_RS64_CANONICAL` algorithm (slot 1). Pure EdDSA
  over edwards25519, deterministic signing, raw 64-octet `R ‖ S`,
  strict canonical-encoding verification per
  ["Taming the Many EdDSAs"](https://eprint.iacr.org/2020/1244)
  Algorithm 2 (cofactored equation only). Slot assignment lives in
  [README](README.md)'s "The Signature Document"; per-algorithm
  conformance rules (key encoding, wire format, signing / verification
  steps, S-component policy, test vectors) live in the algorithm
  document.

- **[`algorithms/v1alpha1/02-ECDSA_SECP256R1_SHA256_RAW_RS64.md`](../algorithms/v1alpha1/02-ECDSA_SECP256R1_SHA256_RAW_RS64.md)**
  — normative specification of the `ECDSA_SECP256R1_SHA256_RAW_RS64`
  algorithm (slot 2). ECDSA over secp256r1 (NIST P-256), SHA-256, fixed
  64-octet raw `R ‖ S`, non-deterministic ephemeral nonce per FIPS 186-5
  §6.3. Slot assignment in [README](README.md); per-algorithm rules
  in the algorithm document.

These hard references — the Markdown references, the protobuf files,
the YAML JSON Schema, and the two algorithm specifications — together
with [README](README.md) are intended to be tight enough that two
independent implementations agree on every conformance question they
cover.

### History (non-normative)

- **`v1alpha1/original-readme.md`** — the historical starting point of the
  repository, preserved for lineage. This file is non-normative and keeps
  its own voice. The shared style guide exempts it from editorial rewrites
  unless the author explicitly asks.

### Diagrams and visual aids (non-normative)

The diagrams below are illustrative companions to the normative
documents. They MUST be kept in sync with the documents they
illustrate, but they are not themselves authoritative; if a diagram
and a normative document disagree, the document wins.

- **[`v1alpha1/DIAGRAM.md`](DIAGRAM.md)** — full end-to-end mermaid view of
  the Signing, Transcription, and Verification API surfaces.
  Companion to the three `*-api.md` design documents and the three
  API `.proto` IDLs. **Maintenance:** any change to a method name,
  state, outcome category, invocation-error category, or stage
  attribution in `v1alpha1/signing-api.md`, `v1alpha1/transcription-api.md`,
  `v1alpha1/verification-api.md`, or [`v1alpha1/transcoding.md`](transcoding.md)
  requires a matching update to `v1alpha1/DIAGRAM.md`.

- **[`v1alpha1/images/api-flow.svg`](images/api-flow.svg)** /
  **[`v1alpha1/images/api-flow.png`](images/api-flow.png)** — the
  higher-level Signing → artifact → Verification flow embedded in
  [README](README.md). **Maintenance:** keep in sync with the
  three `*-api.md` design documents whenever the high-level method
  boundaries shift.

- **[`v1alpha1/images/yaml-artifact-transcription-diagram.svg`](images/yaml-artifact-transcription-diagram.svg)**
  /
  **[`v1alpha1/images/yaml-artifact-transcription-diagram.png`](images/yaml-artifact-transcription-diagram.png)**
  — narrower YAML-form byte-range diagram showing
  `payload_range`, the constrained marker, `signature_carrier_range`
  (markerless), and `signature_document_range` (marker-inclusive)
  across four canonical artifact shapes (signed single document,
  signed multi-document, unsigned, empty-payload signed).
  **Maintenance:** update whenever
  [`v1alpha1/artifact-decomposition.md`](artifact-decomposition.md) renames
  a byte range, the constrained marker profile changes, the
  canonical artifact shapes in [`README.md`](README.md) or
  [`v1alpha1/transcription-api.md`](transcription-api.md) change, or the
  glossary terms `Signature document` / `Signature carrier` shift.
  The SVG header carries the per-change checklist and the PNG
  rebuild command.

Keep the legacy files in the root `images/` directory as relative symlinks
to their counterparts in [`v1alpha1/images/`](images/). Point documentation
at the versioned files. Update the SVG and its rendered PNG together when a
diagram changes.

### Conformance fixtures

Use this suite map with the
[repository conformance rules](../AGENTS.md#conformance-fixtures-normative).

| Spec change | Affected `conformance/v1alpha1/` suite |
| --- | --- |
| `v1alpha1/artifact-decomposition.md`, README's artifact-layout examples, constrained marker profile | `yaml-decomposition/` |
| `v1alpha1/transcription-api.md`, `transcription.proto`, `yaml_sigil.proto` wire shape, `OuterConformance` enum, protobuf-form inner conformance rules | `protobuf-conformance/` |
| `v1alpha1/verification-api.md` YAML signature-carrier safety and Conformance Profile rules (bounds, duplicate known keys, unknown keys, parser resources, tags) | `yaml-signature-conformance/` |
| `v1alpha1/verification-api.md` runtime algorithm support and cryptographic result mapping | `verification-runtime/` |
| `v1alpha1/transcoding.md` canonical YAML carrier and YAML ↔ protobuf round-trip rules | `transcoding/` |
| `Algorithm` enum membership, YAML `alg` string mapping, README's "The Signature Document" alg table | `schema-alignment/` |
| `keyid` constraints (README, `yaml_sigil.proto`, `signing.proto`, `verification.proto`, JSON Schema) | `key-id/` |
| `v1alpha1/base64-requirements.md` | `base64/` |
| `algorithms/v1alpha1/01-ED25519_PUREEDDSA_RAW_RS64_CANONICAL.md` | `alg-ed25519/` |
| `algorithms/v1alpha1/02-ECDSA_SECP256R1_SHA256_RAW_RS64.md` | `alg-ecdsa/` |

## Working on this version

- Consult the hard references for format rules, byte layout, and API
  contracts. Start with [README](README.md) for design rationale.
- Flag disagreements between the README and a hard reference. Follow the
  hard reference for conformance pending a correction.
- Use the [glossary](README.md#glossary) in the specification and related
  protobuf comments. Update affected references together when a term changes.

## Naming

Two names appear together throughout the documents and should not be
confused:

- **`YamlSigil.v1alpha1`** — the overall specification name.
  Used to identify this format as a whole.
- **`YamlSigilSignature.v1alpha1`** — the schema/message name for
  the contents of the signature document. The `schema:` field inside a
  signature document carries this value. In the protobuf form, the
  corresponding message type is `YamlSigilSignature`.

The overall specification is `YamlSigil.v1alpha1`; the structured
metadata that lives inside the signature document is
`YamlSigilSignature.v1alpha1`.

### Word list

Use the [README glossary](README.md#glossary) forms. Common
substitutions and casing:

| Use | Do not use |
| --- | --- |
| **Artifact** (glossary term) | conflating "artifact" with unrelated senses without definition |
| **Payload stream**, **Signature document**, **Signature carrier**, **Verified payload bytes**, **Artifact Decomposition** | ad-hoc synonyms (`body`, `footer`, `sig block`, …) |
| **Transcription**, **Transcoding** (glossary processes) | transcription / transcoding when naming the defined process |
| Signing API, Transcription API, Verification API | signing api, the transcription layer (when naming the spec surface) |
| `YamlSigil.v1alpha1` | Yaml Sigil, YAML Sigil (for the overall specification name) |
| `YamlSigilSignature.v1alpha1` | conflating with the protobuf package alone |
| `yaml_sigil.v1alpha1` (protobuf package) | `nvidia.ddurst.yaml_sigil.v1alpha1`, `YamlSigil.v1alpha1` (as package name) |
| `SignedYamlArtifact`, `YamlSigilSignature` (message types) | signed yaml artifact (prose without `code`) |
| `Verified`, `Unsigned`, `MalformedAttemptedSigned`, `SignedButAlgorithmUnsupported`, `SignedButFailedVerification` | paraphrased verifier outcomes |
| `keyid` | key ID, KeyId (for the signature-document field) |
| canonical `alg` strings (README table) | `ALGORITHM_…` prefixed spellings in YAML-form discussion |

Protobuf IDL discussion may use Buf-style prefixed enum names where the
IDL requires it; spec-level YAML discussion uses unprefixed canonical
`alg` strings per README.
