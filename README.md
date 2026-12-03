# YamlSigil

## tl;dr

`yaml-sigil` defines a user-facing signed in-toto YAML artifact format.
A YAML-form artifact is ordinary payload bytes followed by a final YAML
signature document that can be read (but not validated) without agent
tool calls:

```yaml
some: random
yaml: document
---
schema: YamlSigilSignature.v1alpha1
alg: ED25519_PUREEDDSA_RAW_RS64_CANONICAL
keyid: <optional lookup hint>
signature: <base64url signature>
```

A spec matching this didn't exist in any other form to the best of my
knowledge. This began as an exploratory effort, found its footing, and
even has a Rust implementation:
[yaml-sigil-traits](https://github.com/NVIDIA/yaml-sigil-traits) +
[yaml-sigil-rs](https://github.com/NVIDIA/yaml-sigil-rs).

There are [known deficiencies](v1alpha1/README.md#known-deficiencies) here, but they aren't
too rough around the edges in practice.

You're invited to join in helping advance the effort towards a `v1alpha2`
if you'd like to!

## Summary

<p align="center">
  <img src="v1alpha1/images/api-flow.png" alt="YamlSigil API flow." width="50%">
</p>

`YamlSigil.v1alpha1` defines two concrete in-toto forms for the same signed
artifact model:

- YAML form: payload bytes followed by a final YAML signature document.
- Protobuf form: serialized `SignedYamlArtifact`.

In both forms the signature covers only the payload bytes. The signature
document carries verification inputs: `schema`, `alg`, `keyid`, and
`signature`. Those fields are not authenticated claims.

> [!IMPORTANT]
> `YamlSigil.v1alpha1` defines a payload-signature layer, not a complete
> application security protocol. A `Verified` result authenticates exact
> payload bytes under the verifier's configured key and algorithm policy.
>
> Your human-readable YAML payload can carry purpose and freshness claims. Your
> operating context authorizes the verification key, validates those claims,
> enforces replay policy, and assigns meaning to the verified payload bytes.

## Specification versions

| Version | Contract status | Entry point |
| --- | --- | --- |
| `v1alpha1` | Functionally frozen | [Specification](v1alpha1/README.md) |

## Implementations

The NVIDIA Rust implementation consists of
[`yaml-sigil-traits`](https://github.com/NVIDIA/yaml-sigil-traits) and
[`yaml-sigil-rs`](https://github.com/NVIDIA/yaml-sigil-rs).

Implementations for any language, can be made easily with the
[Language Implementation Kit](implementation-kit/README.md).

## Shared tooling and collections

- [Protobuf IDL](proto/yaml_sigil/)
- [Schemas](schema/README.md) index the versioned signature-document shapes.
- [Algorithm profiles](algorithms/v1alpha1/) define the frozen algorithms;
  [proposals](algorithms/proposals/) remain separate.
- [Conformance](conformance/README.md) indexes fixtures and shared generators.
- [Language Implementation Kit](implementation-kit/README.md) provides
  non-normative language implementation guidance and generation templates.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) for contributions and
[MAINTAINERS.md](MAINTAINERS.md) for hosted maintenance. The
[Apache License 2.0](LICENSE) applies to NVIDIA-authored material. Identified
third-party material retains its source terms in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
