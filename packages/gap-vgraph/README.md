# gap-vgraph 0.1.0

## What it is

This package is the pure-Rust parser, canonical serializer, acyclic macro expander, collect-all static verifier, deterministic SHA-256 digest engine and Graph Engine plus WASM lowering library for Visual GAP (gap.aep.vgraph.v1). It depends only on serde and forbids unsafe code.

## Place in GAP

Visual GAP is the visual programming dialect built on GAP so biosecure humans and AI agents can author, inspect, verify and execute composed units together using standard open-source Rust, Node and browser tooling. It maps the six native composition primitives of GAP into a deterministic capability topology graph checked by both gap-vgraph and gapc at Layer 2 before AEP 2.9.0 Graph Engine, Workspaces and NLA Baseplate activate any unit.

## What ships

- Canonical parser and round-trip emitter (parse_topology_gap and emit_topology_gap) for gap.aep.vgraph.v1 documents with strict duplicate-key and unknown-field rejection.
- Acyclic composite macro expander (expand_macros) enforcing bounded depth plus exposed pin type and authority parity.
- Collect-all static verifier (verify_topology and verify_topology_collect_all) proving zero ambient authority, raw WASI refusal (wasi:http/, wasi:filesystem/, wasi:sockets/ and wasi:cli/environment), transitive linear-capability non-cloning across relays, multigraph Barrier deadlock freedom, 64-cycle truncation refusal (CycleLimitExceeded), mandatory explicit spend caps (UncappedSpendConsumer), ancestor spend ceilings, boundary allowlists and transitive taint declassification.
- Deterministic FIPS 180-4 SHA-256 topology digest (canonical_topology_digest) hashing nodes, pins, edges, budgets, WIT imports, allowlists and macro_def bodies while remaining invariant to source order and canvas x and y coordinates.
- Graph Engine GraphSpec-compatible lowering (compile_to_graph_schedule), wasm32-wasip2 leaf manifests (compile_to_wasm_manifests), the gap-vgraph CLI (check, canonical, digest and version) and three standalone runnable examples under examples/.

## Interfaces

The library exposes VERSION, parse_topology_gap, emit_topology_gap, expand_macros, verify_topology, verify_topology_collect_all, canonical_topology_digest, compile_to_graph_schedule and compile_to_wasm_manifests. It also exports the schema types VisualTopology, VGraphNode, VGraphEdge, BoundaryCapability, MacroDefinition and VGraphError. The binary accepts check, canonical, digest and version.

## Limits

This package parses, verifies, digests and lowers Visual GAP topologies deterministically in memory. It performs no network calls, reads no clocks and spawns no subprocesses. Live Graph Engine execution, Baseplate topology projection and interactive browser authoring ship in AEP 2.9.0.

## Run and test

From the folder packages:

```bash
cargo build --locked -p gap-vgraph
cargo test --locked -p gap-vgraph
cargo clippy --locked -p gap-vgraph --all-targets
target/debug/gap-vgraph check gap-vgraph/examples/audit-pipeline.gap
target/debug/gap-vgraph check gap-vgraph/examples/bounded-stream-loop.gap
target/debug/gap-vgraph check gap-vgraph/examples/macro-declassify-pipeline.gap
```

## Related documents

- [docs/VISUAL-GAP.md](../../docs/VISUAL-GAP.md) for the Visual GAP capability topology specification.
- [docs/GAP-LANGUAGE-SPEC.md](../../docs/GAP-LANGUAGE-SPEC.md) for the normative GAP language specification.
- [docs/GAP-AND-AEP.md](../../docs/GAP-AND-AEP.md) for how GAP topologies lower into AEP 2.9.0 Graph Engine, Workspaces and NLA Baseplate.
- [VERSIONING.md](../../VERSIONING.md) for the version policy that tracks this package.
