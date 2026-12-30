//! Canonical lowering bridge from validated GAP v1.3 JSON/YAML instructions and
//! Visual GAP topologies into pure `gap-canon-kernel`.

use gap_canon_kernel::{
    canonicalize_ast, canonicalize_vgraph_topology, decode_canonical, encode_canonical, ActionKind,
    AgentPermission, CompositionKind, GapPolicyAst, PolicyAttr, Stability, VGraphBoundarySummary,
    VGraphCanonicalTopology, VGraphEdgeSummary, VGraphNodeSummary, MAX_WEIGHT_MICROS,
};
use serde_json::Value;

fn flatten_json_attrs(prefix: &str, value: &Value, out: &mut Vec<PolicyAttr>) {
    match value {
        Value::Null => out.push(PolicyAttr {
            key: prefix.to_string(),
            value: String::from("null"),
        }),
        Value::Bool(b) => out.push(PolicyAttr {
            key: prefix.to_string(),
            value: if *b {
                String::from("true")
            } else {
                String::from("false")
            },
        }),
        Value::Number(n) => out.push(PolicyAttr {
            key: prefix.to_string(),
            value: n.to_string(),
        }),
        Value::String(s) => out.push(PolicyAttr {
            key: prefix.to_string(),
            value: s.clone(),
        }),
        Value::Array(items) => {
            for (idx, item) in items.iter().enumerate() {
                let next = format!("{prefix}[{idx}]");
                flatten_json_attrs(&next, item, out);
            }
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|a, b| gap_canon_kernel::cmp_utf8_bytes(a, b));
            for k in keys {
                if let Some(v) = map.get(k) {
                    let next = if prefix.is_empty() {
                        k.clone()
                    } else {
                        format!("{prefix}.{k}")
                    };
                    flatten_json_attrs(&next, v, out);
                }
            }
        }
    }
}

/// Recursively sort JSON object keys by exact UTF-8 byte order via `gap-canon-kernel`.
pub fn canonicalize_json_value(value: &Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(items.iter().map(canonicalize_json_value).collect()),
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|a, b| gap_canon_kernel::cmp_utf8_bytes(a, b));
            let mut ordered = serde_json::Map::with_capacity(map.len());
            for key in keys {
                if let Some(v) = map.get(key) {
                    ordered.insert(key.clone(), canonicalize_json_value(v));
                }
            }
            Value::Object(ordered)
        }
        other => other.clone(),
    }
}

fn parse_permission_entry(item: &Value) -> Option<AgentPermission> {
    if let Some(s) = item.as_str() {
        if let Some((agent, action)) = s.split_once(':') {
            return Some(AgentPermission {
                agent_id: agent.trim().to_string(),
                action: action.trim().to_string(),
            });
        }
        return Some(AgentPermission {
            agent_id: String::from("*"),
            action: s.trim().to_string(),
        });
    }
    let obj = item.as_object()?;
    let agent_id = obj.get("agent_id").and_then(Value::as_str)?.to_string();
    let action = obj.get("action").and_then(Value::as_str)?.to_string();
    Some(AgentPermission { agent_id, action })
}

/// Lower a validated GAP v1.3 YAML or JSON instruction value into a canonicalized
/// pure-Rust `GapPolicyAst` from `gap-canon-kernel`.
pub fn lower_instruction_to_ast(doc: &Value) -> Result<GapPolicyAst, String> {
    let addr = doc
        .get("address")
        .and_then(Value::as_object)
        .ok_or_else(|| String::from("missing address object"))?;
    let domain = addr
        .get("domain")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| String::from("missing address.domain"))?;
    let id = addr
        .get("id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| String::from("missing address.id"))?;

    let mut guards = Vec::new();
    let mut hard_invariants = Vec::new();
    if let Some(pat_str) = doc.get("pattern").and_then(Value::as_str) {
        guards.push(pat_str.to_string());
    } else if let Some(pat) = doc.get("pattern").and_then(Value::as_object) {
        if let Some(g) = pat.get("guard") {
            if let Some(s) = g.as_str() {
                guards.push(s.to_string());
            } else if let Some(expr) = g.get("expr").and_then(Value::as_str) {
                guards.push(expr.to_string());
            }
        }
        if let Some(constraints) = pat.get("constraints").and_then(Value::as_array) {
            for c in constraints {
                if let Some(s) = c.as_str() {
                    hard_invariants.push(s.to_string());
                }
            }
        }
        if let Some(invs) = pat.get("invariants").and_then(Value::as_array) {
            for inv in invs {
                if let Some(s) = inv.as_str() {
                    hard_invariants.push(s.to_string());
                } else if let Some(obj) = inv.as_object() {
                    let severity = obj
                        .get("severity")
                        .and_then(Value::as_str)
                        .unwrap_or("hard");
                    if severity == "hard" {
                        if let Some(expr) = obj.get("expr").and_then(Value::as_str) {
                            hard_invariants.push(expr.to_string());
                        }
                    }
                }
            }
        }
    }

    let action_label = doc
        .get("action")
        .and_then(|a| a.get("type"))
        .and_then(Value::as_str)
        .unwrap_or("template");
    let action_kind =
        ActionKind::from_label(action_label).map_err(|e| format!("action.type: {e}"))?;

    let comp_label = doc
        .get("composition")
        .and_then(|c| c.get("type"))
        .and_then(Value::as_str)
        .unwrap_or("atomic");
    let composition_kind =
        CompositionKind::from_label(comp_label).map_err(|e| format!("composition.type: {e}"))?;

    let weight_f64 = doc.get("weight").and_then(Value::as_f64).unwrap_or(1.0);
    if !weight_f64.is_finite() || !(0.0..=1.0).contains(&weight_f64) {
        return Err(String::from("weight must be finite in [0.0, 1.0]"));
    }
    let weight_micros =
        ((weight_f64 * f64::from(MAX_WEIGHT_MICROS)).round() as u32).min(MAX_WEIGHT_MICROS);

    let enabled = doc.get("enabled").and_then(Value::as_bool).unwrap_or(true);

    let stability_label = doc
        .get("metadata")
        .and_then(|m| m.get("stability"))
        .and_then(Value::as_str)
        .unwrap_or("experimental");
    let stability =
        Stability::from_label(stability_label).map_err(|e| format!("metadata.stability: {e}"))?;

    let mut required_wraps = Vec::new();
    let mut allowed_permissions = Vec::new();
    let mut denied_actions = Vec::new();

    if let Some(meta) = doc.get("metadata").and_then(Value::as_object) {
        if let Some(w) = meta.get("wrap").and_then(Value::as_str) {
            if !w.is_empty() {
                required_wraps.push(w.to_string());
            }
        }
        if let Some(perms) = meta.get("agent_permission").and_then(Value::as_array) {
            for item in perms {
                if let Some(parsed) = parse_permission_entry(item) {
                    allowed_permissions.push(parsed);
                }
            }
        }
        if let Some(denies) = meta.get("denied_actions").and_then(Value::as_array) {
            for d in denies {
                if let Some(s) = d.as_str() {
                    denied_actions.push(s.to_string());
                }
            }
        }
    }

    let mut attributes = Vec::new();
    for top_key in [
        "action",
        "composition",
        "metadata",
        "extensions",
        "execution",
    ] {
        if let Some(val) = doc.get(top_key) {
            if top_key == "metadata" {
                if let Some(meta_obj) = val.as_object() {
                    let mut keys: Vec<&String> = meta_obj.keys().collect();
                    keys.sort_by(|a, b| gap_canon_kernel::cmp_utf8_bytes(a, b));
                    for k in keys {
                        if matches!(
                            k.as_str(),
                            "agent_permission" | "wrap" | "stability" | "denied_actions"
                        ) {
                            continue;
                        }
                        if let Some(child) = meta_obj.get(k) {
                            flatten_json_attrs(&format!("metadata.{k}"), child, &mut attributes);
                        }
                    }
                }
            } else {
                flatten_json_attrs(top_key, val, &mut attributes);
            }
        }
    }

    let raw = GapPolicyAst {
        schema_version: 13,
        address_domains: vec![domain.to_string()],
        address_ids: vec![id.to_string()],
        guards,
        action_kind,
        composition_kind,
        weight_micros,
        enabled,
        stability,
        required_wraps,
        allowed_permissions,
        hard_invariants,
        denied_actions,
        attributes,
    };
    Ok(canonicalize_ast(&raw))
}

/// Lower and verify canonical round-trip byte encoding for one instruction document.
pub fn encode_instruction_canonical(doc: &Value) -> Result<Vec<u8>, String> {
    let ast = lower_instruction_to_ast(doc)?;
    let bytes = encode_canonical(&ast);
    let decoded = decode_canonical(&bytes).map_err(|e| format!("canonical round-trip: {e}"))?;
    if decoded != ast {
        return Err(String::from("canonical round-trip mismatch"));
    }
    Ok(bytes)
}

/// Lower a verified `gap_vgraph::VisualTopology` into `gap_canon_kernel::VGraphCanonicalTopology`.
pub fn lower_vgraph_to_canonical(topo: &gap_vgraph::VisualTopology) -> VGraphCanonicalTopology {
    let boundaries = topo
        .boundaries
        .iter()
        .map(|b| VGraphBoundarySummary {
            source_node: b.source_node.clone(),
            authority: b.authority.wire_label().to_string(),
            scope: b.scope.clone(),
            max_spend_micro_usd: b.max_spend_micro_usd,
            allowed_consumers: b.allowed_consumers.iter().cloned().collect(),
        })
        .collect();

    let nodes = topo
        .nodes
        .iter()
        .map(|n| VGraphNodeSummary {
            id: n.id.clone(),
            kind: n.kind.wire_label().to_string(),
            component_ref: n.component_ref.clone(),
            fuel_limit: n.budget.fuel_limit,
            max_iterations: n.budget.max_iterations.map(|v| v as u64),
            spend_cap_micro_usd: n.budget.spend_cap_micro_usd,
            capability_binding: n.capability_binding.clone(),
            wit_imports: n.interface.wit_imports.clone(),
            input_pins: n
                .interface
                .inputs
                .iter()
                .map(|p| {
                    format!(
                        "{}:{}:{}:{}:{}",
                        p.name,
                        p.data_type.wire_label(),
                        p.mode.wire_label(),
                        p.taint.wire_label(),
                        p.authority.wire_label()
                    )
                })
                .collect(),
            output_pins: n
                .interface
                .outputs
                .iter()
                .map(|p| {
                    format!(
                        "{}:{}:{}:{}:{}",
                        p.name,
                        p.data_type.wire_label(),
                        p.mode.wire_label(),
                        p.taint.wire_label(),
                        p.authority.wire_label()
                    )
                })
                .collect(),
            required_authorities: n
                .interface
                .required_authorities
                .iter()
                .map(|a| a.wire_label().to_string())
                .collect(),
        })
        .collect();

    let edges = topo
        .edges
        .iter()
        .map(|e| VGraphEdgeSummary {
            id: e.id.clone(),
            source_node: e.source.node.clone(),
            source_pin: e.source.pin.clone(),
            target_node: e.target.node.clone(),
            target_pin: e.target.pin.clone(),
            linear_capability: e.meta.linear_capability,
            capability_lease_id: e.meta.capability_lease_id.clone(),
            policy_label: e.meta.policy_label.clone(),
        })
        .collect();

    canonicalize_vgraph_topology(&VGraphCanonicalTopology {
        schema_id: topo.header.schema_id.clone(),
        kind: topo.header.kind.clone(),
        topology_id: topo.header.topology_id.clone(),
        version: topo.header.version.clone(),
        boundaries,
        nodes,
        edges,
    })
}
