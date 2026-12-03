# AGENTS.md

## Maintainer operations

Ordinary repository work does not require the maintainer guide. Before
performing or advising on hosted maintainer operations—authorizing pull-request
tests, merging, activating or synchronizing a coordination line, exceptional
integration, or reverting `main`—read
[`MAINTAINERS.md`](MAINTAINERS.md) completely.

Whenever a workflow or supporting policy changes, update the matching
procedure in `MAINTAINERS.md` in the same change. Keep that runbook concise,
coherent, and aligned with the executable behavior.

Ordinary copied-ref tests require protected equality for `ci.yml` and its
local `ci-trusted.yml` and `ci-candidate.yml` callees. The static router keeps
inactive matrix expressions out of skipped job names. Reviewed maintainer
staging uses a separate main-only route and canonical
`ci-testing/pr-<number>-<head-sha>` refs. Follow `MAINTAINERS.md` for exact-head
admission, the authoritative Linux aggregate, and automatic App reporting.
The reporter must authenticate the original writer, exact source, current
main ancestry and terminal result before its checks-only token can be used.

Use [`CONTRIBUTING.md`](CONTRIBUTING.md) to choose `main` or an advertised
next-line coordination base before starting work. Keep compatible and
protected-policy changes on `main`; target the active coordination branch only
for next-line work. A coordination branch never supplies its own CI policy.

Coordination branches are optional, temporary contribution bases. After
promotion and successful validation on `main`, target `main` for subsequent
work. Retained recovery refs are closed to contribution intake and routine
synchronization. Follow the
[retirement procedure](MAINTAINERS.md#retire-abandon-or-restart-a-line).

## Agent Documentation Standards

Project-local skills exist under `.agents/skills/` and should remain
discoverable by agents working in this repository. Maintain those skills
according to the
[Agent Skills specification](https://agentskills.io/specification), and
maintain this file according to the
[AGENTS.md standard](https://agents.md/). Keep both portable across compatible
agent clients, without assumptions about user-specific paths or session state.

Use `.agents/skills/update-non-normative/SKILL.md` when updating or reviewing
non-normative companion material after specification changes, including
diagrams, schema-adjacent documentation, conformance indexes, examples, and
cross-references.

## Commit messages

Use Conventional Commits for every commit. Format the subject as
`<type>(<optional scope>): <description>`, keep it under 72 characters, and
choose the smallest accurate type. Follow the sign-off requirements in
`CONTRIBUTING.md`.

## Repository scope

This repository is a **specification**: the normative deliverables are
Markdown and protobuf schema, not application source code. The day-to-day
work is reading, writing, and refining those specification documents.

## Third-party material and attribution

`THIRD_PARTY_NOTICES.md` is the canonical attribution and redistribution
record for standards text, test vectors, parameters, tables, and other
third-party material included in this repository. NVIDIA-authored material is
licensed under Apache-2.0; do not describe identified third-party material as
relicensed under Apache-2.0.

Classify a use before treating it as added or changed third-party material:

- Copied or closely adapted expressive text, code, test vectors, tables,
  non-trivial data, or constants require a source and terms review.
- A citation, hyperlink, standard or dependency name, interface identifier,
  interoperability requirement, or statement of a conventional technical fact
  does not by itself require a `THIRD_PARTY_NOTICES.md` entry. Keep a precise
  citation near the use when it helps implementers or auditors.
- Do not duplicate a complete, self-contained notice merely to catalog it.
  Material that already carries its source, copyright notice, and copying
  condition in the same independently distributed file does not need a second
  entry unless its terms require one. In particular, the complete unchanged
  Developer Certificate of Origin in `CONTRIBUTING.md` does not need a
  duplicate entry.
- For dependencies and container base packages, prefer exact upstream notice
  files collected or installed automatically from the locked build. Keep the
  repository notice attached to a distributed binary, but do not maintain a
  hand-copied crate or operating-system package inventory when those exact
  notices travel with the artifact automatically.

When adding or changing third-party material:

- Update `THIRD_PARTY_NOTICES.md` in the same change. Record the exact source,
  version, section, copyright holder, applicable copying conditions, warranty
  disclaimer, and patent or other intellectual-property caveat.
- Record only terms the source actually states. Do not add speculative
  boilerplate about absent terms.
- Read the source's own copyright notice and terms. For an RFC, check its
  publication stream and the BCP 78 or IETF Trust terms in effect on its
  publication date. Do not assume that RFC test data, tables, ABNF, or code
  blocks are IETF Code Components or covered by a BSD license.
- Copy only the material needed to specify, implement, or test conformance.
  Prefer a precise citation and a short excerpt over reproducing a full table
  or section.
- Ensure every file or other independently distributed material that mentions
  or references either SEC source identifies it by its full title:
  *Standards for Efficient Cryptography 1 (SEC 1)* or
  *Standards for Efficient Cryptography 2 (SEC 2)*.
  Use the full title on the first source reference in each file; the `SEC 1`
  and `SEC 2` short forms may follow within that file.
- Add a short provenance comment next to copied or derived constants and in
  generated text when the format permits comments. State when the identified
  values are not covered by the file's Apache-2.0 declaration.
- Do not alter semantic fixture bytes to add attribution. For binary files,
  signed artifacts, parser inputs, or other exact-byte fixtures, put the
  provenance in the nearest `README.md`, a safe sidecar, and the authoritative
  generator source.
- Preserve applicable non-endorsement language. Do not present YamlSigil as an
  official publication of, or as affiliated with or endorsed by, a cited
  author, publisher, or standards organization.

Keep these instructions durable and repository-focused. Do not record private
correspondence, reviewer identities, or approval history in repository
documentation. After an approved specification change is merged, propagate
the canonical notice through the documented downstream import workflows.

## Document hierarchy

- Read [v1alpha1 maintenance](v1alpha1/AGENTS.md) for any work on that
  specification, including changes to its protobuf definitions, JSON Schema,
  algorithm profiles, conformance fixtures, or kit manifest in shared trees.
- Read the [Language Implementation Kit instructions](implementation-kit/AGENTS.md)
  when maintaining the shared kit or generation templates.

## Protobuf validation

The `proto/` tree is governed by `proto/buf.yaml` (buf v2 format)
using the full `STANDARD` lint rule set with no exceptions.
`buf build proto`, `buf lint proto`, and
`buf format proto --diff --exit-code` MUST pass on every change.

## Conformance fixtures (normative)

Versioned trees under `conformance/` carry static fixtures auditors and
implementers use to validate behavior end-to-end. See
[`conformance/AGENTS.md`](conformance/AGENTS.md) for the per-
subdirectory maintenance contract; in brief, the fixture subdirectories
ship only data — a single Rust generator crate at
[`conformance/rebuild-rs/`](conformance/rebuild-rs/) reproduces every
fixture bit-identically, with per-spec-surface modules under its `src/`
tree. Upstream-source citations (RFC, FIPS, *Standards for Efficient
Cryptography 1 (SEC 1)*, NIST CAVP / ACVP, "Taming the Many EdDSAs", etc.)
live in the per-subdirectory `README.md` and in the rustdoc of the matching
`src/` module.

**Rule for spec edits:** any change to a normative document that
alters input bytes, expected outcomes, enum membership, or stage
attribution MUST be followed by a conformance pass in the affected
subdirectories. Use the suite map in
[`v1alpha1/AGENTS.md`](v1alpha1/AGENTS.md#conformance-fixtures) for this version.

An auditor of the specification SHOULD be able to validate every
shipped fixture against its upstream source by running the
[`conformance/rebuild-rs`](conformance/rebuild-rs/) rebuilder and
diffing the output. If a normative change is merged without the
corresponding conformance update, treat it as a defect.

## Development commands

For work under `conformance/rebuild-rs/xtask/`, also read
[`conformance/rebuild-rs/xtask/AGENTS.md`](conformance/rebuild-rs/xtask/AGENTS.md).
The canonical commands are `check` (also available as `ci`), `image`,
`coverage`, and `coverage-open`. Profiling is omitted because this repository
owns a fixture generator without a performance workload. MCP evaluation is omitted
because the repository has no MCP server.

Prefer `cargo xtask` for typed, Cargo-aware development orchestration. Inspect
and propose changes to overlapping Python scripts before replacing them or
changing their callers, and obtain user approval for that migration. Retain
Python at the pre-checkout and checkout-free boundaries described below.

Run the complete repository-owned, non-release validation sequence from the
repository root:

```shell
cargo xtask check
```

To apply the validator from the current checkout to another repository
checkout, pass its root explicitly:

```shell
cargo xtask check --candidate-root PATH
```

The command still builds and runs the xtask from the current checkout; only
the repository content being validated comes from `PATH`.

`cargo xtask ci` is a visible alias with the same parser and behavior. Select
checks with `--only=fmt,clippy,test` or `--exclude=audit`; the two selectors
conflict, reject empty or unknown names, and preserve registry order. With no
selector, every check runs. Checks fail at the first unsuccessful command.

The registry order is `markdown`, `buf-build`, `buf-lint`, `buf-fmt`, `schema`,
`fmt`, `check`, `clippy`, `test`, `machete`, `deny`, `audit`. Compilation, tests,
and coverage default to `--all-features` only when no feature option is given.
Use Cargo's `--features`, `--all-features`, or `--no-default-features` to select
their features; the last option can be combined with `--features`. Cargo Deny
always uses `--all-features`, matching the repository's `deny.toml` policy.

The default command runs these checks in order:

```shell
rumdl check .
buf build proto
buf lint proto
buf format proto --diff --exit-code
jq empty schema/YamlSigilSignature.v1alpha1.schema.json
(
  cd conformance/rebuild-rs
  cargo fmt --all --check
  cargo check --locked --workspace --all-targets --all-features
  cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
  cargo test --locked --workspace --all-features
)
cargo-machete --with-metadata
(
  cd conformance/rebuild-rs
  cargo-deny --locked --workspace --all-features check bans licenses sources -D warnings
  cargo audit
)
```

Install `rumdl`, `cargo-audit`, `cargo-deny`, and `cargo-machete` with Cargo,
and install `jq`, before running the wrapper:

```shell
cargo install rumdl
cargo +1.98.0 install --locked cargo-audit --version 0.22.2
cargo install --locked cargo-deny --version 0.20.2
cargo install --locked cargo-machete --version 0.9.2
```

Keep the cargo-audit, cargo-deny, and cargo-machete versions aligned with
hosted CI. Cargo Deny reads the repository-wide policy from `deny.toml` and
the workspace-specific license exceptions from
`conformance/rebuild-rs/deny.exceptions.toml`. The locked workspace check
covers the rebuilder, its local helper crate, and the developer xtask. The
`--with-metadata` check resolves normal, development, and build dependency
names across all features, but remains an unused-dependency heuristic; retain
the all-target, all-feature Clippy and test checks as the compilation proof.

For Buf, the xtask uses the executable named by `BUF` when set, then searches
`PATH`, and checks its semantic version against the minimum CLI requirement in
[`conformance/rebuild-rs/xtask/src/ci.rs`](conformance/rebuild-rs/xtask/src/ci.rs).
That file also provides the supported `buf-toolchain` installation command.
Use its Cargo version requirement when installing, and ensure `$CARGO_HOME/bin`
is on `PATH`:

```shell
cargo install --locked --force --version '<supported-version-requirement>' buf-toolchain
```

Replace the placeholder with the requirement from the xtask's installation
guidance. Both hosted paths declare the same crate minimum in
[the trusted workflow](.github/workflows/ci-trusted.yml) and
[the candidate workflow](.github/workflows/ci-candidate.yml). Each runs the
installed validator, enabled by the crate's default features, before using Buf.
The installer verifies the official release's signed checksum manifest and
binary hashes; the validator confirms the installed CLI matches the resolved
crate's upstream version. The crate and CLI versions have distinct roles.

See the [official Buf installation instructions](https://buf.build/docs/cli/installation/)
for other installation methods. Keep the minimum CLI requirement and local
validation sequence aligned with this guidance.

Keep workflows, scripts, and command documentation aligned with the canonical
xtask behavior whenever it changes. Keep `cargo xtask check` provider-neutral.
It must not read, parse, or test a
hosted CI provider's configuration. Its tests should validate the
repository-owned command plan and actionable prerequisite guidance. Hosted CI
may declare the same checks as independent steps, but behavioral alignment is
a review responsibility rather than a source-level dependency between the
xtask and a provider configuration file.

Hosted CI is Linux-only. Pushes to `main`, `ci-testing/*`, and an activated
canonical specification coordination ref run non-publishing CI on an NVIDIA
Linux runner. Ordinary pull-request code runs after `copy-pr-bot` copies an
exactly reviewed head to `pull-request/<number>`. The candidate job binds the
open pull request, copied ref, canonical pull head, exact contribution base, and
protected current `main` before materialization. It installs Rust `1.98.0`,
cargo-audit `0.22.2`, and
cargo-deny `0.20.2` before materializing source, checks out without
credentials, Git filters, LFS, or candidate-selected submodules, requires a
fresh empty runner-temporary source root, and permits root Cargo configuration
only when it is identical to protected current `main`. It has no secret, OIDC,
protected environment, cache-save, or retained-artifact path.

The checkout-free `Required CI reporter` runs from protected `main` on a
GitHub-hosted Linux runner. For copied refs, it binds the CI workflow ID,
path, all three protected workflow blobs, live protected-main and PR base,
repository, push event, run ID and attempt, open pull request, copied ref,
current head, exact raw-author DCO identities, unique authoritative Linux job,
terminal conclusion, and zero artifacts. The authoritative job name must
attest the protected-policy and base objects captured before candidate
execution. Only after exactly repeating that binding may the repository's
GitHub App create `Required CI` for `main` or
the coordination ref's distinct base-specific required verdict on the exact
head. A verdict for one base must not satisfy another.

Python is permitted here only for the pre-checkout candidate binder, the
checkout-free protected reporter, and their deterministic fixtures. Those
policies must run before candidate materialization or App-token creation, as
applicable, and must not compile candidate-controlled Rust. Every Python file
added or materially changed must begin with comments explaining why Python is
justified at that boundary, then document its inputs, trust assumptions,
outputs, mutations, and fail-closed behavior. Keep it standard-library-only
unless a separately reviewed dependency is demonstrably needed. Use a
provider-neutral Cargo xtask for repository validation or maintenance logic
that does not require this pre-checkout boundary.

Keep `.github/scripts/materialize-candidate.sh`, its focused offline test,
`.github/scripts/install-actionlint.sh`, and
`.github/scripts/check-pull-request-commits.sh` identical across
`yaml-sigil-spec`, `yaml-sigil-traits`, and `yaml-sigil-rs`. The commit helper
checks the exact current-base range for merge commits and matching DCO
sign-offs. Keep both Python policy helpers and their focused fixture tests
byte-identical as well; repository constants belong in protected workflow
arguments. Hosted Rust caches may retain Cargo registry source data, but must
not retain target directories or compiled executable outputs.

Validate shell scripts under `.github/scripts` with Shuck before landing
changes. Install it from the `shuck-cli` crate and run it from the repository
root:

```shell
cargo install shuck-cli
shuck check .github/scripts
```

ShellCheck is an acceptable fallback:

```shell
shellcheck .github/scripts/check-pull-request-commits.sh
```

Hosted CI runs its pinned ShellCheck Action for these provider-specific scripts.
Keep this validation outside `cargo xtask check`.

Treat every GitHub Action `uses:` pin update as a potential validation-behavior
change, even when the workflow inputs remain unchanged. While evaluating a
candidate update, compare the Action at the current and candidate immutable
SHAs, including its commands, inputs and defaults, runtime, and transitive
`uses:` dependencies. Determine whether those changes affect the local
`cargo xtask check` equivalent or this exact-command documentation. When an Action
update changes relevant behavior, reify it in hosted CI and, when applicable,
the xtask command plan and this file in the same change. Document any
intentional hosted-versus-local difference without making the xtask depend on
the hosted provider's configuration.

Keep maintenance commands such as `cargo xtask update-acvp` separate from CI
unless hosted validation explicitly needs them. Coverage and image builds are
local, optional operations. `cargo xtask image` retains the verified local
image and cleans its smoke containers and temporary fixture tree; it never
pushes an image.

## Coordinated Buf upgrades

Cargo may select a newer compatible `buf-tools` or `buf-toolchain` release
when resolving dependencies. Coordinate minimum-version changes with
`yaml-sigil-rs` and `yaml-sigil-traits`, updating every applicable requirement
and verification surface in one reviewed change.

This repository currently has no product `buf-tools` dependency. Reconfirm
that before an upgrade, but do not add or update a product dependency without
source evidence that it is required. The applicable surfaces here are the
trusted and candidate `buf-toolchain` Cargo installations in
[the trusted workflow](.github/workflows/ci-trusted.yml) and
[the candidate workflow](.github/workflows/ci-candidate.yml), their validators,
and the provider-neutral CLI prerequisite in
[`conformance/rebuild-rs/xtask/src/ci.rs`](conformance/rebuild-rs/xtask/src/ci.rs).
Keep both hosted paths aligned with the local crate minimum, and update the
CLI minimum according to the published crate-to-CLI mapping. Keep release
numbers in executable configuration rather than prose. A repository `buf.lock`
locks BSR or module dependencies, not the installed CLI, so do not update it
solely for a CLI or Rust helper upgrade.

For each future coordinated upgrade:

- Review the selected Buf, `buf-tools`, and `buf-toolchain` releases and their
  published mapping.
- Update every applicable minimum in one coordinated change, and regenerate only
  Cargo lockfiles that the affected repositories already commit.
- Confirm that no unplanned protobuf-generated output changed.
- Run the local Cargo and reporter/materializer suites, ShellCheck or Shuck,
  actionlint, and Markdown checks.
- Require successful trusted and App-owned candidate CI at the exact reviewed
  heads.
- Confirm that candidate CI retained no artifacts.

## Style guide

Applies to normative and maintenance Markdown in the specification,
`schema/`, `algorithms/`, `conformance/`, and proto-adjacent companions.
See each version's instructions for any exemptions.

Write like you are explaining something to a colleague. Be direct,
specific, and concise. This repository is a specification, not
application code; the audience is implementers, auditors, and reviewers
who need unambiguous rules, not marketing copy.

Use the selected specification version's glossary and naming rules. Keep
cross-references and terminology aligned in the specification, companions,
and protobuf comments.

The Markdown dialect target is GitHub Flavored Markdown (GFM), as
rendered by GitHub repository views. Rely on GitHub's generated
document outline for navigation. Avoid renderer-specific inline
attributes such as `{width=50%}` in new content unless the file
explicitly targets a separate renderer.

### Voice and tone

- Use active voice. "Decompose returns `Unsigned`" not "`Unsigned` is
  returned by Decompose."
- Use second person ("you") when addressing the reader.
- Use present tense. "Verification returns `MalformedAttemptedSigned`"
  not "Verification will return …"
- State facts. Do not hedge with "simply," "just," "easily," or "of
  course."
- RFC 2119 keywords (`MUST`, `SHOULD`, `MAY`, and so on) are normative
  when used in that sense; do not soften or decorate them.

### Things to avoid

These patterns are common in LLM-generated text and erode trust with
technical readers. Remove them during review.

| Pattern | Problem | Fix |
| --- | --- | --- |
| Unnecessary bold | "This is a **critical** step" on routine instructions. | Reserve bold for glossary terms (per README), genuine warnings, and rare emphasis. Prefer `code` for field names, states, and wire identifiers. |
| Em dashes everywhere | "The carrier — which is markerless — crosses the API boundary." | Use commas or split into two sentences. Em dashes are fine sparingly but should not appear multiple times per paragraph. |
| Superlatives | "YamlSigil provides a robust, seamless signing experience." | Say what the format does, not how great it is. |
| Hedge words | "Simply invoke Decompose" or "You can easily verify …" | Drop the adverb. "Invoke Decompose." |
| Emoji in prose | Decorative emoji in specification Markdown. | No emoji in normative prose. |
| Rhetorical questions | "Need byte-identical decomposition? Read on!" | State the purpose directly. |

### Formatting rules

- End every sentence with a period.
- Use `code` formatting for protobuf message and field names, enum
  values, verifier states, YAML mapping keys (`schema`, `alg`,
  `keyid`, `signature`), file paths, and literal octet or wire values.
- Use fenced `yaml` blocks for artifact layout examples, `protobuf` or
  `text` for wire layouts and transcripts, and `shell` for copyable
  tooling commands (`buf`, `cargo`, `jq`, `rumdl`). Do not prefix
  shell commands with `$`:

  ```shell
  buf build proto
  buf lint proto
  buf format proto --diff --exit-code
  ```

- Use tables for structured comparisons (enum mappings, stage
  attribution, fixture inventories). Keep tables simple (no nested
  formatting).
- Use GitHub Flavored Markdown alert notices for non-normative notes
  and implementation asides when the content benefits from a visible
  notice label. Supported labels are `> [!NOTE]`, `> [!TIP]`,
  `> [!IMPORTANT]`, `> [!WARNING]`, and `> [!CAUTION]`. Use plain
  Markdown blockquotes (`>`) for lower-emphasis asides. Do not use bold
  callouts or documentation-framework components this repository does
  not use.
- Do not number section titles. Write "Artifact Decomposition" not
  "Section 3: Artifact Decomposition."
- Do not use colons in titles. Write "Conformance Profiles" not
  "Profiles: Conformance."
- Use colons only to introduce a list. Do not use colons as
  general-purpose punctuation between clauses.
- When editing in-scope Markdown, run `rumdl check` and fix reported
  layout issues. Do not break emphasis (`*…*`, `**…**`) or
  `[markdown](links)` across line wraps.

### Shared terminology

| Use | Do not use |
| --- | --- |
| YAML | yaml, Yaml (for the format name) |
| protobuf | Protobuf (unless starting a sentence) |
| JSON Schema | json schema, Json Schema |
| NVIDIA | Nvidia, nvidia |

## Frozen specification maintenance

Preserve the format, algorithms, API contracts, schema shape, wire identities,
semantic fixture bytes, and conformance outcomes during editorial maintenance
or path corrections to a frozen version. Keep its known deficiencies
documented.

Before changing root `.rumdl.toml` in a way that changes a frozen version's
effective Markdown policy, snapshot the prior effective policy under that
version's directory. Apply it to the version's prose and corresponding
algorithm, conformance, and kit subtrees. For example,
`algorithms/v1alpha1/.rumdl.toml` may extend `../../v1alpha1/.rumdl.toml`.
A frozen snapshot must not extend mutable root policy. Keep directory-based
configuration discovery working with `rumdl check .`; do not force root
`--config`. Preserve each version's historical prose exemptions.

## Root README and finalized versions

- Preserve the root [`README.md`](README.md) sections `tl;dr` and `Summary`,
  including their existing `#tldr` and `#summary` anchors so prior links keep
  working. Keep those sections in the versioned specification README as well.
- When a new specification version is finalized, update the root README's
  `tl;dr`, `Summary`, version/status index, and relevant entry-point links to
  reflect that finalized version. Keep each frozen version's README tied to
  its own contract and preserve the root section anchors across those updates.
- Point overview images at the versioned files used for the displayed
  specification.
