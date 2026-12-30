#![forbid(unsafe_code)]

//! Canonical compilation, cross-format YAML-versus-JSON determinism, monotonic
//! policy composition and Visual GAP digest parity integration tests for `gapc`.

use gapc::{
    canonical_vgraph_digest_hex, compile_source_canonical, compose_policies, decode_canonical,
    lower_vgraph_to_canonical, policy_allows, sha256_hex, Checker, PolicyRequest,
};

#[test]
fn yaml_and_json_compile_to_bit_identical_canonical_bytes_with_shuffled_lists() {
    let checker = match Checker::new() {
        Ok(c) => c,
        Err(e) => panic!("checker init: {e}"),
    };
    let yaml_src = "\
address:
  domain: com.example.finance
  id: pay.v1
pattern:
  guard: \"true\"
  constraints:
    - rollback_ready
    - no_pii
action:
  type: template
  content: authorize payment
weight: 1.0
composition:
  type: atomic
metadata:
  provenance: system.seed
  version: 1.0.0
  stability: stable
  wrap: finance
  agent_permission:
    - agent_id: agent-b
      action: finance.audit
    - agent_id: agent-a
      action: finance.pay
";

    let json_src = r#"{
      "metadata": {
        "agent_permission": [
          { "action": "finance.pay", "agent_id": "agent-a" },
          { "action": "finance.audit", "agent_id": "agent-b" }
        ],
        "wrap": "finance",
        "stability": "stable",
        "version": "1.0.0",
        "provenance": "system.seed"
      },
      "composition": { "type": "atomic" },
      "weight": 1.0,
      "action": { "content": "authorize payment", "type": "template" },
      "pattern": {
        "constraints": ["no_pii", "rollback_ready"],
        "guard": "true"
      },
      "address": { "id": "pay.v1", "domain": "com.example.finance" }
    }"#;

    let from_yaml = match compile_source_canonical(&checker, yaml_src) {
        Ok(v) => v,
        Err(e) => panic!("yaml canonical compile: {e:?}"),
    };
    let from_json = match compile_source_canonical(&checker, json_src) {
        Ok(v) => v,
        Err(e) => panic!("json canonical compile: {e:?}"),
    };
    assert_eq!(from_yaml.len(), 1);
    assert_eq!(from_yaml, from_json);
    assert_eq!(sha256_hex(&from_yaml[0]), sha256_hex(&from_json[0]));

    let ast = match decode_canonical(&from_yaml[0]) {
        Ok(a) => a,
        Err(e) => panic!("decode canonical: {e}"),
    };
    let composed = compose_policies(&ast, &ast);
    assert_eq!(composed, ast);

    let req = PolicyRequest {
        agent_id: String::from("agent-a"),
        action: String::from("finance.pay"),
        wraps: vec![String::from("finance")],
        satisfied_invariants: vec![String::from("no_pii"), String::from("rollback_ready")],
    };
    assert!(policy_allows(&composed, &req));
}

#[test]
fn vgraph_lowering_matches_gap_vgraph_canonical_digest() {
    let src = "\
schema_id: gap.aep.vgraph.v1
kind: aep.visual.topology
format: gap
json: prohibited
topology_id: gapc-canon-vgraph-v1
version: 1.0.0
node: id=src | kind=leaf_nodelet | fuel_limit=100000
pin_out: node=src | name=out | data_type=text | mode=barrier
node: id=sink | kind=boundary_sink | fuel_limit=100000
pin_in: node=sink | name=inp | data_type=text | mode=barrier
edge: id=e1 | from_node=src | from_pin=out | to_node=sink | to_pin=inp
";
    let topo = match gap_vgraph::parse_topology_gap(src) {
        Ok(t) => t,
        Err(e) => panic!("parse vgraph: {e}"),
    };
    let lowered = lower_vgraph_to_canonical(&topo);
    assert_eq!(
        canonical_vgraph_digest_hex(&lowered),
        gap_vgraph::canonical_topology_digest(&topo)
    );
}

#[test]
fn every_shipped_v13_fixture_compiles_canonically_and_roundtrips() {
    let checker = match Checker::new() {
        Ok(c) => c,
        Err(e) => panic!("checker init: {e}"),
    };
    let fixtures_dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gap-schema-profile-v13/fixtures");
    let entries = match std::fs::read_dir(&fixtures_dir) {
        Ok(e) => e,
        Err(e) => panic!("readdir {}: {e}", fixtures_dir.display()),
    };
    let mut count = 0usize;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("gap") {
            continue;
        }
        let text = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => panic!("read {}: {e}", path.display()),
        };
        let compiled = match compile_source_canonical(&checker, &text) {
            Ok(v) => v,
            Err(e) => panic!("canonical compile {}: {e:?}", path.display()),
        };
        assert!(
            !compiled.is_empty(),
            "fixture {} must emit payload",
            path.display()
        );
        for bytes in compiled {
            let decoded = match decode_canonical(&bytes) {
                Ok(a) => a,
                Err(e) => panic!("decode {}: {e}", path.display()),
            };
            assert_eq!(gapc::encode_canonical(&decoded), bytes);
        }
        count += 1;
    }
    assert!(
        count >= 4,
        "expected at least 4 shipped fixtures, found {count}"
    );
}
