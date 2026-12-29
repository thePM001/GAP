# Changelog

This is the public GAP open-source tree. Dated product changes belong here. README teaching and the package folders are not the same set of work and this file does not claim the public tree is fully upgraded.

## 2026-12-28 - Visual GAP verifier soundness, examples and gapc integration

- Hardened packages/gap-vgraph static verification and digest integrity across seven soundness boundaries: raw wasi:http/ import refusal, multigraph parallel Stream plus Barrier cycle deadlock rejection (BarrierDeadlock), transitive node-level untrusted and confidential taint declassification, mandatory explicit spend_cap_micro_usd on spend-bounded consumers (UncappedSpendConsumer), transitive linear-capability non-cloning across relay chains, deterministic macro_def body hashing aligned across CLI and verify_topology digests and DENY on miss CycleLimitExceeded refusal above 64 elementary cycles.
- Aligned compile_to_graph_schedule with AEP 2.9.0 Graph Engine GraphSpec schedules (ordered nodes vector plus loop exit_target and on_bound_exceeded), added three standalone runnable .gap examples under packages/gap-vgraph/examples/ and wired Visual GAP verification plus gapc vgraph-project into packages/gapc.
- Updated docs/VISUAL-GAP.md, README.md, packages/gap-vgraph/README.md and packages/gapc/README.md with live parser tokens, consistent five-package documentation and standalone Cargo quickstarts verified by packages/gapc/tests/repo_policy.rs.
- Confirmed full workspace formatting, clippy, secret-hygiene and conformance test suites green across all five crates ahead of the public snapshot release.

## 2026-12-28 - Visual GAP capability topology IR crate and specification

- Added the pure-Rust packages/gap-vgraph crate (0.1.0) implementing the Visual GAP MIMO-FSM capability topology IR (gap.aep.vgraph.v1): canonical parser and round-trip emitter, acyclic macro expander, collect-all static verifier (zero ambient authority, linear capability non-cloning and cycle guards, barrier deadlock detection, ancestor spend ceiling compliance, non-forged capability edges, boundary allowlists and taint declassification), deterministic SHA-256 topology digest and gap-vgraph CLI.
- Published the normative Visual GAP specification at docs/VISUAL-GAP.md and documented Visual GAP across README.md, docs/README.md, docs/GAP-AND-AEP.md, VERSIONING.md and gap-versions.toml with AEP 2.9.0 Workspaces and NLA Baseplate runtime integration.

## 2026-11-30 - Profile crate 0.3.0 without template methods or rank wall

- Removed the three generated template modules (ParseGapSource, LiveAdmitGapProfile and EnabledIsLoadTime) from packages/gap-schema-profile-v13.
- Removed the obsolete leftover rank wall and its wall id from `packages/gap-schema-profile-v13` (`0.3.0`) and `packages/gapc` (`0.3.0`). Live authorization uses `agent_permission` and the closed v1.3 meta schema rejects undeclared metadata fields.
- Synced schemas/gap-meta-schema-v1.3.json, GAP meta schema v1.3.json and packages/gap-schema-profile-v13/src/schema_v13.body so live schema descriptions and docs align with the 0.3.0 profile crate.

## 2026-11-30 - Normative GAP spec, gapdsl parser crate and shipped-only adoption ladder

- Published the normative GAP Language Specification v1.1 at `docs/GAP-LANGUAGE-SPEC.md` (RFC 2119 requirements mapped to executable conformance tests) aligned with `gap-versions.toml` and `VERSIONING.md`.
- Published the normative `gapdsl` EBNF grammar, static typing rules and deterministic evaluation semantics at `docs/GAPDSL-GRAMMAR.md`.
- Added the pure-std `packages/gapdsl` crate (`0.1.0`) with a bounded lexer/parser, static type checker, deterministic evaluator and conformance suite (`packages/gapdsl/tests/conformance.rs`).
- Wired `gapdsl::parse` into `gapc` (`0.2.0`) so `gapc check` rejects syntactically invalid `gapdsl` expressions in structured `pattern.guard` and `pattern.invariants` at Layer 2.
- Removed unshipped Layer 1 constrained decoding from rung 1 of the Six-Rung Ladder in `README.md` so the adoption ladder names only shipped layers, with a repository policy test enforcing alignment.

## 2026-11-13 - The README files follow the GAP page

The root README is rewritten around the seven sections of the GAP page: Six Native Primitives, Everything as Instruction, Write. Check. Admit., Instructions Generate Instructions, Structural Governance, Mathematically Verified and Six-Rung Ladder. Each section says what it is, what the tree ships, where it lives and how to run or test it.

- The README now describes the language itself. It lists the eleven top level fields, the six composition types, the five action types, the eleven scanner names and the three severities of a constraint. A test reads these lists from the live schema and fails when the README does not name one of them.
- Quick start moved to the top with the build of gapc, its four commands and the output of a clean check.
- Each rule is written once. A test fails when a line of the README repeats.
- Four documents under docs receive the detail that left the README: LIVE-EVALUATION.md, FILE-FORMAT.md, GAP-AND-AEP.md and GAP-AND-CONSTRAINED-DECODING.md. No text was dropped.
- The three packages, the schemas folder and the docs folder each carry a README. The package README files share one shape of eight parts and state the input format of the two binaries.
- A sentence that named two files outside this tree left the README. Seven package files lost a head comment that named an internal format. No code line changed.
- The tests live in `packages/gapc/tests/repo_policy.rs` and run with cargo test on each push. No Admit outcome and no version changed.

## 2026-11-09 - Host extensions in the live schema

- Meta schema v1.3 accepts an optional top-level extensions object. Each key names one host and holds an object whose fields that host defines. gapc and live Admit ignore the content. AEP keeps its own policy keys such as lrp_id, ede_repos and the CAW subprotocols block under extensions.aep, so its reference policies pass gapc check while metadata remains closed.
- The change adds an optional field, so the schema version remains 1.3 as VERSIONING.md allows. The schema `$id` is unchanged.
- `gap-schema-profile-v13` is 0.2.1 because its embedded schema body changed. No Admit outcome changed.
- A gapc test proves that a host object passes, that a host value which is not an object fails and that a host name outside lower case letters, digits and underscores fails.

## 2026-11-08 - GAP CI, gapc and one source for the profile crate

GAP now checks itself. `.github/workflows/ci.yml` runs cargo fmt, cargo clippy with warnings denied, cargo test and `gapc check` over every fixture on each push from a clean checkout.

- `packages/gapc` is the GAP compiler. `gapc check` validates `.gap` sources against the live meta schema v1.3 and the load time profile walls. `gapc compile` writes JSON-encoded GAP.
- Meta schemas moved to kebab case names under `schemas/`. The v1 file is `schemas/gap-meta-schema-v1.1.json` to match its `$id`. The old root names remain as byte copies for one release.
- Meta schema v1.3 accepts the optional `metadata.aep_version` field that live AEP reference policies carry.
- `gap-schema-profile-v13` 0.2.0 is the one source of the live Admit profile. It takes the live AEP semantics: trust_score and trust_tier close the leftover rank wall, an undeclared agent_permission leaves that wall open and a declared empty list closes it. The crate depends on serde_json and yaml-rust2 only and AEP holds a byte pinned copy.
- The profile reader is a full YAML 1.2 reader. The old reader stopped at the first block scalar and dropped every field below it, so a trust_ring under a block scalar never reached the leftover rank wall. Reals such as `weight: 1.0` now read as numbers.
- Fixtures validate against the live schema: the duplicate pattern wrap and prefix keys are gone, agent_permission names agent-a as an object record and aep_version is 2.9.0.
- README examples pass `gapc check`. The YAML example quotes `guard: "true"` and the JSON example uses a template action.
- `VERSIONING.md` and `gap-versions.toml` link the language specification, schema, crate and AEP versions. The README names AEP 2.9.0.
- The orphan `src/probe.rs` file is removed.

## 2026-09-12 - agent_permission on the public tree

Live README teaching now names collect-all Admit after freeze-at-seal and the 1000 ms kernel pulse, with Layer 1 constrained decoding as optional authoring rather than Admit. Live trust bundle teaching is sha256-structure, presence of trust_ring is Deny and agent permission is agent_permission.

Public schema, the profile package, README and fixtures now name agent_permission. Remaining package work is the leftover rank wall id, closed-wall capsule digest teaching of sha256-structure while the package still hashes with FNV-1a, package license files that still say UNLICENSED and the fit document that still claims no remaining holes.

This snapshot does not ship a teaching envelope that runs collect-all then Apply, a teaching runtime that loads, seals, freezes, waits and Applies after Admit or a constrained decode engine that takes language model API inputs.
