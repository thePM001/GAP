# gap-vgraph 0.1.0

## What it is

This package is the pure-Rust parser, canonical serializer, acyclic macro expander, static capability verifier, deterministic SHA-256 digest engine and compiler lowering library for Visual GAP (gap.aep.vgraph.v1). It depends only on serde and forbids unsafe code.

## Place in GAP

Visual GAP is the visual programming system built on GAP's instructions language so biosecure humans and AI agents can author, inspect and verify composed units together. It maps GAP's six native composition primitives into a deterministic capability topology graph and sits alongside gapdsl at Layer 2 static verification before AEP 2.9.0 Workspaces, NLA Baseplate and the Base Node activate any instruction.

## What ships

- Canonical parser and round-trip emitter (parse_topology_gap and emit_topology_gap) for gap.aep.vgraph.v1 topology documents with strict duplicate-key and unknown-field rejection.
- Acyclic composite macro expander (expand_macros) with bounded recursion depth plus exposed pin type and authority parity checks.
- Collect-all static verifier (verify_topology and verify_topology_collect_all) proving zero ambient authority, non-cloning linear capability discipline, cycle-free linear grants, barrier deadlock freedom, ancestor spend ceiling compliance, non-forged capability edges, boundary allowlist compliance and tainted-input declassifier gates.
- Deterministic FIPS 180-4 SHA-256 topology digest (canonical_topology_digest) invariant to source ordering and visual layout coordinates.
- Lowering compilers (compile_to_graph_schedule and compile_to_wasm_manifests) plus the gap-vgraph binary (check, canonical, digest and version).

## Interfaces

The library exposes VERSION, parse_topology_gap, emit_topology_gap, expand_macros, verify_topology, verify_topology_collect_all, canonical_topology_digest, compile_to_graph_schedule, compile_to_wasm_manifests and the schema types VisualTopology, VGraphNode, VGraphEdge, BoundaryCapability, MacroDefinition and VGraphError. The binary accepts check, canonical, digest and version subcommands.

## Limits

This package parses, verifies, digests and lowers Visual GAP topologies deterministically in memory. It performs no network calls, reads no clocks and spawns no subprocesses. Live execution, Validation Walls enforcement and browser rendering run in AEP 2.9.0 Workspaces, NLA Baseplate and the Visual GAP Inspector.

## Run and test

From the folder packages:

    cargo test --locked -p gap-vgraph
    cargo clippy --locked -p gap-vgraph --all-targets

## Related documents

- [docs/VISUAL-GAP.md](../../docs/VISUAL-GAP.md) for the Visual GAP capability topology specification.
- [docs/GAP-LANGUAGE-SPEC.md](../../docs/GAP-LANGUAGE-SPEC.md) for the normative GAP language specification.
- [docs/GAP-AND-AEP.md](../../docs/GAP-AND-AEP.md) for how GAP topologies lower into AEP 2.9.0 Workspaces and NLA Baseplate.
- [VERSIONING.md](../../VERSIONING.md) for the version policy that tracks this package.
