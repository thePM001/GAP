# Visual GAP - Capability Topology IR

Visual GAP is the graphical MIMO-FSM capability topology representation of Governed Agentic Programming (gap.aep.vgraph.v1). Every GAP instruction, composition step and governance boundary projects onto an inspectable directed multigraph whose execution authority is statically verified before any runtime unit starts. Everything in this specification runs standalone using standard stable Rust Cargo, Node and a browser with zero proprietary server dependencies.

## Mapping GAP Primitives to Circular Units

GAP defines six native composition primitives and structural governance metadata. Visual GAP maps each construct directly onto canonical parser tokens with explicit radial input and output pins:

| GAP construct | Canonical Visual GAP token and shape | Static guarantee |
| --- | --- | --- |
| atomic instruction | Circular leaf_nodelet unit with typed radial pins (pin_in and pin_out) | Zero ambient host imports (wasi:filesystem/, wasi:sockets/, wasi:http/ and wasi:cli/environment denied statically) |
| sequence and pipeline | Directed edge wiring source pin_out to target pin_in | Pin data_type parity plus transitive node-level taint hygiene enforced across every edge and relay |
| conditional and barrier join | Synchronized mode=barrier input pins on unit perimeter | Pure Barrier and mixed Stream plus Barrier multigraph cycle deadlocks rejected statically (BarrierDeadlock) |
| loop composition | Pure mode=stream feedback cycle with explicit max_iterations bound | Unbounded cycles (UnboundedStreamCycle), >64-cycle explosions (CycleLimitExceeded) and linear capabilities in cycles (LinearCapabilityInCycle) rejected statically |
| parallel branches | Distinct concurrent leaf_nodelet units fed by mode=stream broadcast pins | Linear capabilities cannot fan out directly or through relay chains (LinearCapabilityFanout) |
| abstraction | Reusable macro_def instantiated via macro_instance with max_depth | Acyclic flattening with exposed pin type plus authority parity and macro-sensitive canonical SHA-256 digests |
| governance boundaries | Dashed AEP Execution Boundary with boundary grants on boundary_source units | Unwired requests (AmbientAuthorityViolation), forged edges (ForgedCapabilityEdge), unauthorized consumers (ConsumerNotAllowed), uncapped spend consumers (UncappedSpendConsumer) and overspend (BudgetCeilingExceeded) return DENY on miss |

## Canonical File Format

A Visual GAP topology is a plain UTF-8 .gap document carrying six mandatory header lines:

    schema_id: gap.aep.vgraph.v1
    kind: aep.visual.topology
    format: gap
    json: prohibited
    topology_id: example-audit-pipeline-v1
    version: 1.0.0

Record lines use pipe-separated key=value fields: boundary, node, pin_in, pin_out, edge, macro_def, macro_pin_in, macro_pin_out, macro_node, macro_node_pin_in, macro_node_pin_out and macro_edge. Visual layout coordinates x and y persist node positions on canvas and are excluded from the canonical FIPS 180-4 SHA-256 topology digest so dragging units never alters cryptographic identity. Mutating any node, pin, edge, budget, allowlist, WIT import or macro_def body alters the canonical digest deterministically.

## Collect-All Static Verification

Checking a topology via gap-vgraph check or gapc check executes collect-all verification and rejects any topology violating one or more invariants:

- Zero ambient authority: every required_authorities claim (network, filesystem, spend, secret or process) must trace along typed capability pins back to a declared boundary on a boundary_source.
- Raw WASI sandbox firewall: leaf units cannot import wasi:filesystem/, wasi:sockets/, wasi:http/ or wasi:cli/environment (ForbiddenWasiImport).
- Transitive linear-capability discipline: single-use linear_capability=true wires cannot fan out at their source pin or through any downstream relay node (LinearCapabilityFanout) and cannot enter any cyclic feedback loop (LinearCapabilityInCycle).
- Multigraph deadlock freedom and bounded enumeration: Tarjan strongly connected components plus bounded Johnson cycle enumeration reject pure Barrier cycles and mixed Stream plus Barrier cycles even when a parallel Stream edge shares the same node pair (BarrierDeadlock). Pure Stream cycles require max_iterations >= 1 (UnboundedStreamCycle) and graphs exceeding 64 elementary cycles return DENY on miss with CycleLimitExceeded.
- Strict spend ceiling compliance: every consumer attached to a spend-capped boundary (max_spend_micro_usd) must declare an explicit spend_cap_micro_usd (UncappedSpendConsumer). Cumulative consumer demand cannot exceed the boundary ceiling (BudgetCeilingExceeded).
- Transitive taint declassification: untrusted external data (taint=untrusted_external) and confidential data (taint=confidential toward public) cannot cross non-declassifier units into lower-taint sinks without passing through a kind=declassifier gate (TaintEscalation).

## Standalone Quickstart (Outside-User Toolchain)

Build and run all bundled examples with standard stable Rust Cargo from the packages directory:

    cd packages
    cargo build --locked -p gap-vgraph -p gapc
    target/debug/gap-vgraph check gap-vgraph/examples/audit-pipeline.gap
    target/debug/gap-vgraph check gap-vgraph/examples/bounded-stream-loop.gap
    target/debug/gap-vgraph check gap-vgraph/examples/macro-declassify-pipeline.gap
    target/debug/gap-vgraph digest gap-vgraph/examples/audit-pipeline.gap
    target/debug/gapc check gap-vgraph/examples/audit-pipeline.gap
    target/debug/gapc vgraph-project gap-schema-profile-v13/fixtures/governance.gap

## Runtime Integration with AEP 2.9.0 and NLA Baseplate

Visual GAP executes across four standalone AEP 2.9.0 surfaces without requiring any private host services:

- AEP 2.9.0 Graph Engine (aep-graph-engine validate-vgraph and aep-graph-engine run-vgraph) lowers verified .gap topologies directly into GraphSpec schedules and executes them with SHA-256 hash-chained checkpoints.
- AEP 2.9.0 Workspaces (aep-workspace graph-check, aep-workspace graph-export and aep-workspace promote) verifies workspace topologies and automatically refuses promoting drafts carrying invalid Visual GAP files.
- NLA Baseplate (baseplate topology and GET /api/topology) links canonical aep-vgraph-ir directly to project signed .nlab bundles, Base Nodelets and plain-word grants into canonical gap.aep.vgraph.v1 topologies verifiable by gap-vgraph check.
- Visual GAP Studio (AEP-User-Experience/vgraph-inspector/index.html) opens offline in any standard browser with zero eval or innerHTML sinks to author units, edit radial pins, wire edges, drag persisted x and y coordinates, verify live with Rust-equivalent checks and export canonical .gap files.
