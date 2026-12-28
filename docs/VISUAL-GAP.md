# Visual GAP - Capability Topology IR

Visual GAP is the graphical MIMO-FSM capability topology representation of Governed Agentic Programming (gap.aep.vgraph.v1). Every GAP instruction, composition step and governance boundary projects onto an inspectable directed multigraph whose execution authority is statically verified before any runtime unit starts.

## Mapping GAP Primitives to Circular Units

GAP defines six native composition primitives and structural governance metadata. Visual GAP maps each construct directly onto graph elements with explicit radial input and output pins:

| GAP construct | Visual GAP representation | Static guarantee |
| --- | --- | --- |
| atomic instruction | Circular execution unit (Atomic) with typed radial pins | Zero ambient host imports (wasi:http, wasi:filesystem and wasi:sockets denied unless explicitly wired) |
| sequence and pipeline | Directed Data wire from source output pin to target input pin | Type compatibility and taint hygiene enforced at every wire |
| conditional and barrier join | Barrier input pins on circular unit perimeter | Mixed Stream and Barrier cycle deadlocks rejected statically |
| loop composition | Bounded cyclic subgraph with explicit max_cycles guard | Linear capabilities forbidden inside cyclic feedback paths |
| parallel branches | Distinct concurrent units fed by explicit broadcast data pins | Linear capabilities cannot fan out to multiple consumers |
| abstraction | Reusable MacroDefinition with typed exposed pins and bounded depth | Acyclic expansion with strict pin type and authority parity |
| governance boundaries | Dashed CAW sandbox contour with explicit boundary plugs (BoundaryCapability) | Unwired capability requests fail with DENY on miss |

## Canonical File Format

A Visual GAP topology is a plain UTF-8 .gap document carrying schema_id gap.aep.vgraph.v1 and format gap. Visual coordinates (canvas_x and canvas_y) are stored for diagram rendering and excluded from the canonical SHA-256 topology digest so repositioning units on screen never alters cryptographic identity.

## Collect-All Static Verification

Running gap-vgraph check executes collect-all verification and rejects any topology that violates one or more invariants:

- Zero ambient authority: every unit requesting a network, filesystem, secret or spend capability must hold a valid explicit Capability wire originating from a declared BoundaryCapability source.
- Linear capability discipline: linear capabilities cannot fan out to multiple consumers (LinearCapabilityFanout) and cannot sit inside cyclic feedback loops (LinearCapabilityInCycle).
- Deadlock freedom: Tarjan strongly connected component analysis rejects unbounded cycles and mixed Stream plus Barrier cycle deadlocks (MixedCycleDeadlock).
- Spend ceiling compliance: cumulative downstream unit spend ceilings (spend_cap_micro_usd) cannot exceed the ancestor boundary capability budget (BudgetCeilingExceeded).
- Non-forged authority and allowlists: leaf units cannot forge capability edges (ForgedCapabilityEdge) and every capability consumer must appear in the boundary allowlist (ConsumerNotAllowed) when restricted.
- Taint declassification: untrusted external data must pass through an explicit Declassifier unit before reaching privileged sinks.

## Runtime Integration with AEP 2.9.0 and NLA Baseplate

Visual GAP belongs to the GAP language specification and executes across two AEP 2.9.0 runtime surfaces:

- AEP 2.9.0 Workspaces (aep-workspace graph-check and aep-workspace graph-export) verifies .gap capability topologies and exports live circular unit graphs for the browser Visual GAP Inspector.
- NLA Baseplate (baseplate topology and GET /api/topology) projects installed ML-DSA-65 signed .nlab bundles, Base Nodelets and plain-word capability grants (folder, port and egress) directly into a live gap.aep.vgraph.v1 topology with deterministic SHA-256 digest verification and DENY on miss highlighting inside the Baseplate Control Canvas.

## Reference Implementation

The pure-Rust reference crate ships in packages/gap-vgraph/. Run the package tests from the packages folder using cargo test -p gap-vgraph and inspect the binary version with gap-vgraph version.
