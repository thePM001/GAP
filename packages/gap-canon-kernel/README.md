# gap-canon-kernel 0.1.0

## What it is

This package is the pure zero-unsafe canonical serializer, decoder, meet-semilattice policy composer and Visual GAP canonical topology helper for GAP. It uses only the Rust standard library with zero external dependencies, zero serde_json, zero jsonschema, zero yaml_rust2 and zero HashMap.

## Place in GAP

gap-canon-kernel sits beneath gapc inside Layer 2 (Write. Check. Admit.) and is byte-pinned into AEP-Components/gap-canon-kernel/crate in AEP 2.9 alongside machine-checked Lean 4 determinism, injectivity and monotonicity proofs under AEP-Components/lean/Aep29/GapCanon/.

## What ships

- A typed pure-Rust GAP Policy AST (GapPolicyAst, AgentPermission, PolicyAttr, ActionKind, CompositionKind, Stability and PolicyRequest).
- A deterministic total-order canonicalizer (canonicalize_ast) and equivalence predicate (ast_equiv) sorting and deduplicating all AST collections by exact UTF-8 byte order.
- A self-delimiting canonical byte encoder (encode_canonical) and strict decoder (decode_canonical) using canonical base-16 continuation varints.
- A meet-semilattice policy composer (compose_policies) and DENY-on-miss evaluator (policy_allows) proving monotonicity, associativity, commutativity and idempotence.
- Extractable Visual GAP canonical topology encoding and pure-Rust FIPS 180-4 SHA-256 helpers matching packages/gap-vgraph/src/digest.rs.
- Cross-format YAML-versus-JSON, property-based round-trip and negative control tests in packages/gap-canon-kernel/tests/determinism.rs.

## Interfaces

The library exposes GapPolicyAst, AgentPermission, PolicyAttr, PolicyRequest, ActionKind, CompositionKind, Stability, CodecError, canonicalize_ast, ast_equiv, encode_canonical, decode_canonical, compose_policies, policy_allows, VGraphCanonicalTopology, canonicalize_vgraph_topology, encode_vgraph_canonical_lines, canonical_vgraph_digest_hex, sha256_bytes and sha256_hex.

## Limits

This package performs pure in-memory canonicalization, binary encoding, decoding, policy composition and topology hashing. Schema validation (jsonschema Draft 2020-12) and YAML or JSON parsing remain in gapc and gap-schema-profile-v13.

## Run and test

From the folder packages:

    cargo test --locked -p gap-canon-kernel
    cargo clippy --locked -p gap-canon-kernel --all-targets

## Related documents

- [packages/gapc/README.md](../gapc/README.md) for the GAP compiler that lowers validated instructions through this kernel.
- [packages/gap-vgraph/README.md](../gap-vgraph/README.md) for Visual GAP topology verification and canonical digest parity.
- [VERSIONING.md](../../VERSIONING.md) for the version policy that tracks this package.
