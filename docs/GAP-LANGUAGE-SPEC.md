# GAP Language Specification

**Language specification version:** v1.1  
**Live meta schema:** v1.3 (`schemas/gap-meta-schema-v1.3.json`)  
**Aligned AEP release:** AEP 2.9.0  
**Version policy:** [VERSIONING.md](../VERSIONING.md) and `gap-versions.toml`

This document is the normative specification for GAP (Governed Agentic Programming). The key words **MUST**, **MUST NOT**, **REQUIRED**, **SHOULD**, **SHOULD NOT** and **MAY** in this document are to be interpreted as described in RFC 2119.

---

## 1. Scope and Versioning

- **GAP-SPEC-001:** The canonical version values of this specification, the live meta schema, the crates and the aligned AEP release **MUST** live in `gap-versions.toml` and agree with `VERSIONING.md`.
- **GAP-SPEC-002:** The live meta schema at `schemas/gap-meta-schema-v1.3.json` **MUST** declare JSON Schema Draft 2020-12 (`https://json-schema.org/draft/2020-12/schema`) and its immutable `$id` (`https://gap-lang.aep.dev/schemas/gap-meta-schema-v1.3.json`).
- **GAP-SPEC-003:** The embedded schema body in `packages/gap-schema-profile-v13/src/schema_v13.body` **MUST** be byte-identical to `schemas/gap-meta-schema-v1.3.json`.

---

## 2. Source Encoding and Document Format

- **GAP-SPEC-004:** A GAP source file **MUST** use UTF-8 encoding and the `.gap` extension.
- **GAP-SPEC-005:** A GAP source **MUST** be valid YAML 1.2 or valid JSON. Both syntaxes **MUST** decode through the same reader (`gap_schema_profile_v13::read_gap_documents`) and compile to identical JSON-encoded instruction values.
- **GAP-SPEC-006:** A YAML `.gap` file **MAY** contain multiple documents separated by `---`. A document is a GAP instruction when it carries an `address` object with non-empty string fields `domain` and `id`. Non-instruction documents in a multi-document stream are skipped by `gapc check`. A source with zero instruction documents **MUST** fail `gapc check`.
- **GAP-SPEC-007:** A GAP source judged directly at Live Admit (`parse_gap_source`) **MUST** contain exactly one instruction document; multi-document streams **MUST** be rejected at Admit.
- **GAP-SPEC-008:** Top-level instruction objects and `metadata` objects are closed (`additionalProperties: false`). Unknown properties **MUST** fail schema validation. Host-specific metadata **MUST** live under the optional top-level `extensions` object, keyed by lowercase host names matching `^[a-z][a-z0-9_]*$`, where each value is an object ignored by `gapc` and Live Admit.

---

## 3. Instruction Anatomy

Every GAP instruction **MUST** declare six required top-level properties and **MAY** declare five optional properties (eleven top-level properties total):

| Field | Requirement | Normative summary |
| --- | --- | --- |
| `address` | REQUIRED | Reverse-domain `domain` and unique `id` (with optional `.vN` suffix) |
| `pattern` | REQUIRED | Non-empty string or closed `PatternObject` (`guard`, `input`, `output`, `on`, `constraints`, `validators`, `geometry`, `invariants`) |
| `action` | REQUIRED | One of five action types: `template`, `structured`, `code`, `reference`, `pipeline` |
| `weight` | REQUIRED | Finite number in `[0.0, 1.0]` |
| `composition` | REQUIRED | One of six native primitives: `atomic`, `sequence`, `conditional`, `loop`, `parallel`, `abstraction` |
| `metadata` | REQUIRED | Provenance, semantic `version`, `stability` and structural governance fields |
| `types` | OPTIONAL | Named inline `TypeDefinition` map referenced by `pattern` and `action` |
| `execution` | OPTIONAL | Retry (`max_attempts`, `backoff`), `timeout_ms` and `on_exhaustion` |
| `weight_estimation` | OPTIONAL | MLE weight estimation parameters (`enabled`, `min_samples`, `decay_window`, `floor`) |
| `enabled` | OPTIONAL | Load-time boolean flag (default `true`) |
| `extensions` | OPTIONAL | Host-owned extension objects (such as `extensions.aep`) |

- **GAP-SPEC-009:** Every `action` **MUST** carry the fields required by its `type`: `content` for `template`; `schema` for `structured`; `language` (`rego`, `javascript`, `python` or `typescript`) and `content` for `code`; `address` for `reference`; `steps` for `pipeline`.
- **GAP-SPEC-010:** Every `composition` **MUST** carry the fields required by its `type`: `steps` for `sequence`; `condition` and `then` for `conditional`; `body`, `until` and `max_iterations` (`>= 1`) for `loop`; `branches` and `merge` (`all`, `any` or `majority`) for `parallel`.

---

## 4. Pattern Guards and gapdsl Expressions

- **GAP-SPEC-011:** A `PatternObject.guard` **MUST** be either a string or a `ConstraintExpression` object with a non-empty `expr` field. Any other type or an empty `expr` **MUST** close wall `gap:pattern:guard`.
- **GAP-SPEC-012:** Every `ConstraintExpression` in `pattern.guard` or `pattern.invariants` whose `lang` is `"gapdsl"` or omitted (default `"gapdsl"`) **MUST** conform to the `gapdsl` EBNF grammar defined in [docs/GAPDSL-GRAMMAR.md](GAPDSL-GRAMMAR.md).
- **GAP-SPEC-013:** `gapc check` **MUST** reject any instruction containing a syntactically invalid `gapdsl` expression at Layer 2.
- **GAP-SPEC-014:** Structured `ConstraintExpression` severity **MUST** be one of `hard` (blocks activation), `soft` (logged) or `advisory` (informational).

---

## 5. Governance and Live Admit Semantics

- **GAP-SPEC-015 (Agent permission):** Authorization **MUST** be expressed through `metadata.agent_permission` grants (`agent_id` + `action` objects or `"agent/action"` / `"action"` strings). When an instruction declares `agent_permission`, a request matching no grant **MUST** close wall `gap:agent_permission:<agent>:<action>` with the exact reason `"this agent does not have permission for this action"`. A declared empty `agent_permission: []` **MUST** close on every agent action request. When `agent_permission` is omitted, the wall remains open so other walls decide.
- **GAP-SPEC-016 (Wrap and prefix binding):** An instruction declaring `metadata.wrap` or `metadata.action_path_prefix` **MUST** bind only when the request wrap equals `wrap` or the request `action_path` matches `action_path_prefix` on a segment boundary (`:` or `/`). A non-binding request **MUST** close wall `gap:wrap:bind`. Writing and security stems are always-on and bind without a wrap or prefix.
- **GAP-SPEC-017 (Load-time `enabled` flag):** `enabled: false` is a load-time flag only. A disabled instruction **MUST** remain loaded and **MUST** continue to be evaluated by Live Admit (`enabled` never skips Admit).
- **GAP-SPEC-018 (Collect-all Admit):** Live Admit **MUST** evaluate every applicable wall in one pass and report the complete deduplicated, sorted set of closed walls. An action is allowed if and only if zero walls closed.
- **GAP-SPEC-019 (Capsule seal and replay):** Closed-wall capsule sealing **MUST** hash sealed bytes with `sha256-structure` (64 lowercase hex characters). Identical sealed bytes **MUST** be classified as replay. Every retry **MUST** reseal a new capsule with a fresh digest.
- **GAP-SPEC-020 (Enforcement layers and adoption ladder):** Layer 2 (`gapc check`) validates schema conformance, load-time walls and `gapdsl` syntax. Layer 3 (Admit then Apply) judges live actions in collect-all Admit. Layer 1 constrained decoding is optional, unshipped authoring assistance and is never Admit.

---

## 6. Requirement-to-Test Traceability

| Requirement ID | Verifying test or check |
| --- | --- |
| `GAP-SPEC-001` | `packages/gapc/tests/repo_policy.rs` (`crate_versions_match_gap_versions`, `versioning_document_names_every_value`) |
| `GAP-SPEC-002` | `packages/gapc/tests/repo_policy.rs` (`schema_files_are_kebab_case_and_named_by_their_id`) |
| `GAP-SPEC-003` | `packages/gapc/tests/repo_policy.rs` (`live_schema_has_one_body`) |
| `GAP-SPEC-004`, `GAP-SPEC-005` | `packages/gapc/src/lib.rs` (`json_and_yaml_compile_to_the_same_instruction`, `block_scalars_check_like_the_kernel_reads_them`) |
| `GAP-SPEC-006` | `packages/gapc/src/lib.rs` (`multi_document_source_reads_every_instruction`, `source_without_instruction_fails`) |
| `GAP-SPEC-007` | `packages/gap-schema-profile-v13/src/lib.rs` (`admit_source_holds_one_instruction`) |
| `GAP-SPEC-008` | `packages/gapc/src/lib.rs` (`unknown_metadata_field_fails_schema`, `host_extensions_hold_host_keys`) |
| `GAP-SPEC-009`, `GAP-SPEC-010` | `packages/gapc/tests/repo_policy.rs` (`every_fixture_passes_gapc_check`, `readme_instruction_examples_pass_gapc_check`) |
| `GAP-SPEC-011` | `packages/gapc/src/lib.rs` (`structured_guard_without_expr_closes_the_guard_wall`) |
| `GAP-SPEC-012`, `GAP-SPEC-013` | `packages/gapdsl/tests/conformance.rs` and `packages/gapc/src/lib.rs` (`invalid_gapdsl_guard_or_invariant_fails_check`) |
| `GAP-SPEC-014` | `packages/gapc/tests/repo_policy.rs` (`readme_names_the_vocabulary_of_the_live_schema`) |
| `GAP-SPEC-015` | `packages/gap-schema-profile-v13/src/lib.rs` (`agent_a_may_write_not_agent_b`, `empty_list_refuses_on_miss_for_agent_action`, `undeclared_agent_permission_keeps_the_wall_open`) |
| `GAP-SPEC-016` | `packages/gap-schema-profile-v13/src/lib.rs` (`wrap_finance_not_inventory`) |
| `GAP-SPEC-017` | `packages/gap-schema-profile-v13/src/lib.rs` (`enabled_false_still_evaluates_agent_permission`) |
| `GAP-SPEC-018` | `packages/gap-closed-wall-deny/src/lib.rs` (`two_closed_walls_are_both_named`) |
| `GAP-SPEC-019` | `packages/gap-closed-wall-deny/src/lib.rs` (`same_sealed_bytes_are_replay`, `retry_reseals_new_capsule`) |
| `GAP-SPEC-020` | `packages/gapc/tests/repo_policy.rs` (`spec_and_grammar_documents_align_with_versions`, `adoption_ladder_names_only_shipped_layers`) |
