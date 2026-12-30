// crate: gapc
// GAP compiler. Reads .gap sources (JSON or YAML 1.2, one instruction per document)
// with the same reader the live kernel uses, checks every instruction against the GAP
// meta schema v1.3 and the load-time live profile walls, and compiles instructions to
// JSON-encoded GAP.

pub mod canon;

pub use canon::{
    canonicalize_json_value, encode_instruction_canonical, lower_instruction_to_ast,
    lower_vgraph_to_canonical,
};
pub use gap_canon_kernel::{
    ast_equiv, canonical_vgraph_digest_hex, canonicalize_ast, canonicalize_vgraph_topology,
    compose_policies, decode_canonical, encode_canonical, encode_vgraph_canonical_lines,
    policy_allows, sha256_bytes, sha256_hex, ActionKind, AgentPermission, CodecError,
    CompositionKind, GapPolicyAst, PolicyAttr, PolicyRequest, Stability, VGraphBoundarySummary,
    VGraphCanonicalTopology, VGraphEdgeSummary, VGraphNodeSummary, MAX_WEIGHT_MICROS,
};
use gap_schema_profile_v13::{compile_guard_wall, read_gap_documents, AdmitWall, SCHEMA_V13_JSON};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Return true when a `.gap` source declares Visual GAP (`schema_id: gap.aep.vgraph.v1`).
pub fn is_visual_gap_source(source: &str) -> bool {
    gap_canon_kernel::is_visual_gap_header(source, gap_vgraph::VGRAPH_SCHEMA_ID)
}

fn check_visual_gap_source(source: &str) -> SourceReport {
    let mut report = SourceReport::default();
    let topo = match gap_vgraph::parse_topology_gap(source) {
        Ok(t) => t,
        Err(e) => {
            report.problems.push(Problem {
                document: Some(0),
                message: format!("visual gap parse error: {e}"),
            });
            return report;
        }
    };
    match gap_vgraph::verify_topology_collect_all(&topo) {
        Ok(verified) => {
            let lowered = lower_vgraph_to_canonical(&verified.topology);
            let _digest = canonical_vgraph_digest_hex(&lowered);
            report
                .instructions
                .push(format!("vgraph:{}", verified.topology.header.topology_id));
        }
        Err(errs) => {
            for e in errs {
                report.problems.push(Problem {
                    document: Some(0),
                    message: format!("visual gap verify error: {e}"),
                });
            }
        }
    }
    report
}

fn sanitize_vgraph_id(raw: &str) -> String {
    gap_canon_kernel::sanitize_vgraph_identifier(raw)
}

/// Deterministically project a classic GAP v1.3 instruction (`atomic`, `sequence`, `conditional`,
/// `loop`, `parallel` or `abstraction`) into a canonical verified Visual GAP (`gap.aep.vgraph.v1`)
/// topology string.
pub fn project_instruction_to_vgraph(doc: &Value) -> Result<String, String> {
    let addr = address_of(doc);
    let topo_id = format!("projected-{}", sanitize_vgraph_id(&addr));
    let comp_type = doc
        .get("composition")
        .and_then(|c| c.get("type"))
        .and_then(Value::as_str)
        .unwrap_or("atomic");

    let mut out = String::new();
    out.push_str(&format!("schema_id: {}\n", gap_vgraph::VGRAPH_SCHEMA_ID));
    out.push_str(&format!("kind: {}\n", gap_vgraph::VGRAPH_KIND));
    out.push_str(&format!("format: {}\n", gap_vgraph::VGRAPH_FORMAT));
    out.push_str("json: prohibited\n");
    out.push_str(&format!("topology_id: {topo_id}\n"));
    out.push_str("version: 1.0.0\n");

    match comp_type {
        "sequence" => {
            let steps = doc
                .get("composition")
                .and_then(|c| c.get("steps"))
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            if steps.is_empty() {
                out.push_str(
                    "node: id=step_0 | kind=leaf_nodelet | fuel_limit=250000 | x=420 | y=280\n",
                );
                out.push_str(
                    "pin_out: node=step_0 | name=out | data_type=structured | mode=barrier\n",
                );
            } else {
                for (i, step) in steps.iter().enumerate() {
                    let label = step
                        .get("address")
                        .and_then(|a| a.get("id"))
                        .and_then(Value::as_str)
                        .map(sanitize_vgraph_id)
                        .unwrap_or_else(|| format!("step_{i}"));
                    let id = format!("s{i}_{label}");
                    let x = 220 + i * 260;
                    out.push_str(&format!(
                        "node: id={id} | kind=leaf_nodelet | component_ref=gap:{label} | fuel_limit=250000 | x={x} | y=280\n"
                    ));
                    if i > 0 {
                        out.push_str(&format!(
                            "pin_in: node={id} | name=inp | data_type=structured | mode=barrier\n"
                        ));
                    }
                    out.push_str(&format!(
                        "pin_out: node={id} | name=out | data_type=structured | mode=barrier\n"
                    ));
                    if i > 0 {
                        let prev_label = steps[i - 1]
                            .get("address")
                            .and_then(|a| a.get("id"))
                            .and_then(Value::as_str)
                            .map(sanitize_vgraph_id)
                            .unwrap_or_else(|| format!("step_{}", i - 1));
                        let prev_id = format!("s{}_{prev_label}", i - 1);
                        out.push_str(&format!(
                            "edge: id=e_seq_{i} | from_node={prev_id} | from_pin=out | to_node={id} | to_pin=inp\n"
                        ));
                    }
                }
            }
        }
        "parallel" => {
            let branches = doc
                .get("composition")
                .and_then(|c| c.get("branches"))
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            out.push_str(
                "node: id=fanout | kind=leaf_nodelet | fuel_limit=150000 | x=220 | y=300\n",
            );
            out.push_str(
                "pin_out: node=fanout | name=dispatch | data_type=structured | mode=stream\n",
            );
            out.push_str(
                "node: id=merge_sink | kind=boundary_sink | fuel_limit=150000 | x=980 | y=300\n",
            );
            let count = branches.len().max(2);
            for i in 0..count {
                let id = format!("branch_{i}");
                let y = 160 + i * 140;
                out.push_str(&format!(
                    "node: id={id} | kind=leaf_nodelet | fuel_limit=250000 | x=600 | y={y}\n"
                ));
                out.push_str(&format!(
                    "pin_in: node={id} | name=inp | data_type=structured | mode=stream\n"
                ));
                out.push_str(&format!(
                    "pin_out: node={id} | name=res | data_type=receipt | mode=barrier\n"
                ));
                out.push_str(&format!(
                    "pin_in: node=merge_sink | name=in_{i} | data_type=receipt | mode=barrier\n"
                ));
                out.push_str(&format!(
                    "edge: id=e_fan_{i} | from_node=fanout | from_pin=dispatch | to_node={id} | to_pin=inp\n"
                ));
                out.push_str(&format!(
                    "edge: id=e_join_{i} | from_node={id} | from_pin=res | to_node=merge_sink | to_pin=in_{i}\n"
                ));
            }
        }
        "loop" => {
            let max_iter = doc
                .get("composition")
                .and_then(|c| c.get("max_iterations"))
                .and_then(Value::as_u64)
                .unwrap_or(8)
                .max(1);
            out.push_str(&format!(
                "node: id=loop_body | kind=leaf_nodelet | fuel_limit=300000 | max_iterations={max_iter} | x=480 | y=280\n"
            ));
            out.push_str(
                "pin_in: node=loop_body | name=state_in | data_type=structured | mode=stream\n",
            );
            out.push_str(
                "pin_out: node=loop_body | name=state_out | data_type=structured | mode=stream\n",
            );
            out.push_str(
                "node: id=loop_check | kind=leaf_nodelet | fuel_limit=150000 | x=820 | y=280\n",
            );
            out.push_str(
                "pin_in: node=loop_check | name=candidate | data_type=structured | mode=stream\n",
            );
            out.push_str(
                "pin_out: node=loop_check | name=retry | data_type=structured | mode=stream\n",
            );
            out.push_str("edge: id=e_fwd | from_node=loop_body | from_pin=state_out | to_node=loop_check | to_pin=candidate\n");
            out.push_str("edge: id=e_back | from_node=loop_check | from_pin=retry | to_node=loop_body | to_pin=state_in\n");
        }
        "conditional" => {
            out.push_str(
                "node: id=guard | kind=leaf_nodelet | fuel_limit=150000 | x=260 | y=300\n",
            );
            out.push_str(
                "pin_out: node=guard | name=branch_sel | data_type=structured | mode=barrier\n",
            );
            out.push_str(
                "node: id=then_branch | kind=leaf_nodelet | fuel_limit=250000 | x=640 | y=200\n",
            );
            out.push_str(
                "pin_in: node=then_branch | name=inp | data_type=structured | mode=barrier\n",
            );
            out.push_str(
                "pin_out: node=then_branch | name=out | data_type=receipt | mode=barrier\n",
            );
            out.push_str(
                "node: id=else_branch | kind=leaf_nodelet | fuel_limit=250000 | x=640 | y=400\n",
            );
            out.push_str(
                "pin_in: node=else_branch | name=inp | data_type=structured | mode=barrier\n",
            );
            out.push_str(
                "pin_out: node=else_branch | name=out | data_type=receipt | mode=barrier\n",
            );
            out.push_str(
                "node: id=join_sink | kind=boundary_sink | fuel_limit=100000 | x=1020 | y=300\n",
            );
            out.push_str(
                "pin_in: node=join_sink | name=then_in | data_type=receipt | mode=barrier\n",
            );
            out.push_str(
                "pin_in: node=join_sink | name=else_in | data_type=receipt | mode=barrier\n",
            );
            out.push_str("edge: id=e_then | from_node=guard | from_pin=branch_sel | to_node=then_branch | to_pin=inp\n");
            out.push_str("edge: id=e_else | from_node=guard | from_pin=branch_sel | to_node=else_branch | to_pin=inp\n");
            out.push_str("edge: id=e_join_t | from_node=then_branch | from_pin=out | to_node=join_sink | to_pin=then_in\n");
            out.push_str("edge: id=e_join_e | from_node=else_branch | from_pin=out | to_node=join_sink | to_pin=else_in\n");
        }
        "abstraction" => {
            let mname = sanitize_vgraph_id(&addr);
            out.push_str(&format!("macro_def: name={mname} | max_depth=3\n"));
            out.push_str(&format!(
                "macro_pin_in: macro={mname} | name=inp | data_type=structured | mode=barrier\n"
            ));
            out.push_str(&format!(
                "macro_pin_out: macro={mname} | name=out | data_type=receipt | mode=barrier\n"
            ));
            out.push_str(&format!(
                "macro_node: macro={mname} | id=body | kind=leaf_nodelet | fuel_limit=250000\n"
            ));
            out.push_str(&format!(
                "macro_node_pin_in: macro={mname} | node=body | name=inp | data_type=structured | mode=barrier\n"
            ));
            out.push_str(&format!(
                "macro_node_pin_out: macro={mname} | node=body | name=out | data_type=receipt | mode=barrier\n"
            ));
            out.push_str(&format!(
                "macro_edge: macro={mname} | id=mi | from_node=macro_in | from_pin=inp | to_node=body | to_pin=inp\n"
            ));
            out.push_str(&format!(
                "macro_edge: macro={mname} | id=mo | from_node=body | from_pin=out | to_node=macro_out | to_pin=out\n"
            ));
            out.push_str(
                "node: id=input_src | kind=leaf_nodelet | fuel_limit=100000 | x=240 | y=300\n",
            );
            out.push_str(
                "pin_out: node=input_src | name=inp | data_type=structured | mode=barrier\n",
            );
            out.push_str(&format!(
                "node: id=inst | kind=macro_instance | macro_name={mname} | x=640 | y=300\n"
            ));
            out.push_str("pin_in: node=inst | name=inp | data_type=structured | mode=barrier\n");
            out.push_str("pin_out: node=inst | name=out | data_type=receipt | mode=barrier\n");
            out.push_str(
                "node: id=sink | kind=boundary_sink | fuel_limit=100000 | x=1040 | y=300\n",
            );
            out.push_str("pin_in: node=sink | name=out | data_type=receipt | mode=barrier\n");
            out.push_str(
                "edge: id=e_in | from_node=input_src | from_pin=inp | to_node=inst | to_pin=inp\n",
            );
            out.push_str(
                "edge: id=e_out | from_node=inst | from_pin=out | to_node=sink | to_pin=out\n",
            );
        }
        _ => {
            let unit_id = sanitize_vgraph_id(&addr);
            out.push_str(&format!(
                "node: id={unit_id} | kind=leaf_nodelet | component_ref=gap:{unit_id} | fuel_limit=250000 | x=520 | y=280\n"
            ));
            out.push_str(&format!(
                "pin_out: node={unit_id} | name=receipt | data_type=receipt | mode=barrier\n"
            ));
            out.push_str(
                "node: id=sink | kind=boundary_sink | fuel_limit=100000 | x=960 | y=280\n",
            );
            out.push_str("pin_in: node=sink | name=receipt | data_type=receipt | mode=barrier\n");
            out.push_str(&format!(
                "edge: id=e_out | from_node={unit_id} | from_pin=receipt | to_node=sink | to_pin=receipt\n"
            ));
        }
    }

    let parsed = gap_vgraph::parse_topology_gap(&out)
        .map_err(|e| format!("projected topology parse error: {e}"))?;
    let _ = gap_vgraph::verify_topology(&parsed)
        .map_err(|e| format!("projected topology verify error: {e}"))?;
    Ok(out)
}

/// One parsed document of a .gap source with its zero-based position.
#[derive(Clone, Debug, PartialEq)]
pub struct Document {
    pub index: usize,
    pub value: Value,
}

/// One problem found in a .gap source. document is None for whole-source problems.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub document: Option<usize>,
    pub message: String,
}

/// Result of checking one .gap source.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceReport {
    pub instructions: Vec<String>,
    pub skipped: usize,
    pub problems: Vec<Problem>,
}

impl SourceReport {
    pub fn ok(&self) -> bool {
        self.problems.is_empty()
    }
}

/// The GAP meta schema v1.3 validator built from the schema the profile crate embeds.
pub struct Checker {
    validator: jsonschema::Validator,
}

impl Checker {
    pub fn new() -> Result<Self, String> {
        let schema: Value = serde_json::from_str(SCHEMA_V13_JSON)
            .map_err(|e| format!("embedded GAP meta schema v1.3 is not JSON: {e}"))?;
        let validator = jsonschema::draft202012::new(&schema)
            .map_err(|e| format!("embedded GAP meta schema v1.3 does not compile: {e}"))?;
        Ok(Self { validator })
    }

    /// Schema errors of one instruction as path and message lines. Empty means valid.
    pub fn schema_errors(&self, instruction: &Value) -> Vec<String> {
        let mut raw_errors = Vec::new();
        for err in self.validator.iter_errors(instruction) {
            let loc = err.instance_path().to_string();
            let ptr = if loc.is_empty() { "/" } else { loc.as_str() };
            raw_errors.push(format!("schema {ptr}: {err}"));
        }
        gap_canon_kernel::sort_dedup_by(&raw_errors, |a, b| gap_canon_kernel::cmp_utf8_bytes(a, b))
    }

    /// Check one `.gap` source text (classic GAP v1.3 YAML/JSON or Visual GAP `gap.aep.vgraph.v1`).
    pub fn check_source(&self, source: &str) -> SourceReport {
        if is_visual_gap_source(source) {
            return check_visual_gap_source(source);
        }
        let docs = match read_documents(source) {
            Ok(d) => d,
            Err(message) => {
                return SourceReport {
                    instructions: Vec::new(),
                    skipped: 0,
                    problems: vec![Problem {
                        document: None,
                        message,
                    }],
                };
            }
        };
        let mut report = SourceReport::default();
        for doc in docs {
            if !is_instruction(&doc.value) {
                report.skipped += 1;
                continue;
            }
            report.instructions.push(address_of(&doc.value));
            let mut diags = self.schema_errors(&doc.value);
            diags.extend(load_time_wall_problems(&doc.value));
            for message in diags {
                report.problems.push(Problem {
                    document: Some(doc.index),
                    message,
                });
            }
        }
        if report.instructions.is_empty() {
            report.problems.push(Problem {
                document: None,
                message: String::from(
                    "no GAP instruction document: an instruction has an address object with domain and id",
                ),
            });
        }
        report
    }
}

/// Read a .gap source into its documents with the live kernel reader.
/// JSON-encoded GAP is one document. YAML GAP source may hold several documents.
pub fn read_documents(source: &str) -> Result<Vec<Document>, String> {
    let mut parsed_docs = Vec::new();
    let mut err_buf = String::new();
    read_gap_documents(source, &mut parsed_docs, &mut err_buf);
    if !err_buf.is_empty() {
        return Err(err_buf);
    }
    let mut docs = Vec::with_capacity(parsed_docs.len());
    for (index, raw_val) in parsed_docs.into_iter().enumerate() {
        docs.push(Document {
            index,
            value: canonicalize_json_value(&raw_val),
        });
    }
    Ok(docs)
}

fn instruction_address_parts(v: &Value) -> Option<(&str, &str)> {
    let addr = v.get("address")?.as_object()?;
    let domain = addr.get("domain")?.as_str()?;
    let id = addr.get("id")?.as_str()?;
    if domain.is_empty() || id.is_empty() {
        return None;
    }
    Some((domain, id))
}

/// An instruction document carries an address object with a domain and an id.
pub fn is_instruction(v: &Value) -> bool {
    matches!(instruction_address_parts(v), Some((d, i)) if !d.is_empty() && !i.is_empty())
}

/// domain/id of an instruction.
pub fn address_of(v: &Value) -> String {
    match instruction_address_parts(v) {
        Some((domain, id)) => format!("{domain}/{id}"),
        None => {
            let domain = v["address"]["domain"].as_str().unwrap_or("");
            let id = v["address"]["id"].as_str().unwrap_or("");
            format!("{domain}/{id}")
        }
    }
}

/// Walls that close on the document alone. A structured pattern.guard without expr
/// closes on every request, so the instruction can never Admit.
/// The agent permission and wrap walls depend on the request and are judged at Admit.
pub fn load_time_wall_problems(doc: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    let mut wall = AdmitWall::open("");
    compile_guard_wall(doc, &mut wall);
    if wall.closed {
        problems.push(format!("wall {} closed: {}", wall.id, wall.reason));
    }
    for diag in gapdsl_expression_problems(doc) {
        problems.push(diag);
    }
    problems
}

/// Validate structured `gapdsl` expressions in `pattern.guard` and `pattern.invariants`.
/// A `ConstraintExpression` whose `lang` is absent or `"gapdsl"` must parse under `gapdsl::parse`.
pub fn gapdsl_expression_problems(doc: &Value) -> Vec<String> {
    let mut diags = Vec::new();
    let Some(pat) = doc.get("pattern").and_then(Value::as_object) else {
        return diags;
    };
    let mut targets: Vec<(String, &serde_json::Map<String, Value>)> = Vec::new();
    if let Some(guard) = pat.get("guard").and_then(Value::as_object) {
        targets.push((String::from("pattern.guard"), guard));
    }
    if let Some(invs) = pat.get("invariants").and_then(Value::as_array) {
        for (idx, item) in invs.iter().enumerate() {
            if let Some(obj) = item.as_object() {
                targets.push((format!("pattern.invariants[{idx}]"), obj));
            }
        }
    }
    for (path, obj) in targets {
        let lang = obj.get("lang").and_then(Value::as_str).unwrap_or("gapdsl");
        if lang != "gapdsl" {
            continue;
        }
        if let Some(expr) = obj.get("expr").and_then(Value::as_str) {
            if let Err(err) = gapdsl::parse(expr) {
                diags.push(format!("gapdsl {path}: {err}"));
            }
        }
    }
    diags
}

/// Compile a `.gap` source through `gap-canon-kernel` into deterministic byte-pinned
/// canonical policy payloads.
pub fn compile_source_canonical(
    checker: &Checker,
    source: &str,
) -> Result<Vec<Vec<u8>>, Vec<Problem>> {
    let instructions = compile_source(checker, source)?;
    let mut encoded = Vec::with_capacity(instructions.len());
    for (idx, doc) in instructions.iter().enumerate() {
        let bytes = encode_instruction_canonical(doc).map_err(|message| {
            vec![Problem {
                document: Some(idx),
                message,
            }]
        })?;
        encoded.push(bytes);
    }
    Ok(encoded)
}

/// Compile a .gap source to its JSON-encoded GAP instructions. Fails when the check fails.
/// Every validated instruction is lowered and round-trip verified through `gap-canon-kernel`
/// and emitted with canonical UTF-8 sorted object keys.
pub fn compile_source(checker: &Checker, source: &str) -> Result<Vec<Value>, Vec<Problem>> {
    let report = checker.check_source(source);
    if !report.ok() {
        return Err(report.problems);
    }
    let docs = read_documents(source).map_err(|e| {
        vec![Problem {
            document: None,
            message: e,
        }]
    })?;
    let mut out = Vec::new();
    for d in docs {
        if !is_instruction(&d.value) {
            continue;
        }
        encode_instruction_canonical(&d.value).map_err(|message| {
            vec![Problem {
                document: Some(d.index),
                message: format!("gap-canon-kernel lowering failed: {message}"),
            }]
        })?;
        out.push(canonicalize_json_value(&d.value));
    }
    Ok(out)
}

/// Every .gap file under the given paths. Directories are walked in sorted order.
pub fn collect_gap_files(paths: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    for p in paths {
        collect_into(p, &mut out, true)?;
    }
    Ok(out)
}

fn collect_into(p: &Path, out: &mut Vec<PathBuf>, named: bool) -> Result<(), String> {
    let meta = fs::metadata(p).map_err(|e| format!("{}: {e}", p.display()))?;
    if meta.is_file() {
        if named || p.extension().is_some_and(|x| x == "gap") {
            out.push(p.to_path_buf());
        }
        return Ok(());
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(p)
        .map_err(|e| format!("{}: {e}", p.display()))?
        .map(|e| e.map(|x| x.path()))
        .collect::<Result<_, _>>()
        .map_err(|e| format!("{}: {e}", p.display()))?;
    entries.sort();
    for e in entries {
        collect_into(&e, out, false)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const YAML_OK: &str = "address:\n  domain: com.example.finance\n  id: pay.v1\npattern:\n  guard: \"true\"\naction:\n  type: template\n  content: pay\nweight: 1.0\ncomposition:\n  type: atomic\nmetadata:\n  provenance: system.seed\n  version: 1.0.0\n  stability: experimental\n  wrap: finance\n  agent_permission:\n    - agent_id: agent-a\n      action: finance.pay\n";

    fn checker() -> Checker {
        match Checker::new() {
            Ok(c) => c,
            Err(e) => panic!("{e}"),
        }
    }

    #[test]
    fn yaml_instruction_checks_clean() {
        let r = checker().check_source(YAML_OK);
        assert_eq!(r.problems, Vec::new());
        assert_eq!(
            r.instructions,
            vec![String::from("com.example.finance/pay.v1")]
        );
    }

    #[test]
    fn json_and_yaml_compile_to_the_same_instruction() {
        let c = checker();
        let from_yaml = compile_source(&c, YAML_OK).unwrap_or_default();
        let json = serde_json::to_string(&from_yaml[0]).unwrap_or_default();
        let from_json = compile_source(&c, &json).unwrap_or_default();
        assert_eq!(from_yaml.len(), 1);
        assert_eq!(from_yaml, from_json);
    }

    #[test]
    fn unknown_metadata_field_fails_schema() {
        let src = YAML_OK.replace("  wrap: finance\n", "  wrap: finance\n  framework: x\n");
        let r = checker().check_source(&src);
        assert!(!r.ok());
        assert!(r.problems.iter().any(|p| p.message.contains("framework")));
    }

    #[test]
    fn aep_version_must_be_a_release_number() {
        let good = YAML_OK.replace(
            "  wrap: finance\n",
            "  wrap: finance\n  aep_version: 2.9.0\n",
        );
        assert!(checker().check_source(&good).ok());
        let bad = YAML_OK.replace(
            "  wrap: finance\n",
            "  wrap: finance\n  aep_version: \"2.9\"\n",
        );
        assert!(!checker().check_source(&bad).ok());
    }

    #[test]
    fn host_extensions_hold_host_keys() {
        let good = format!(
            "{YAML_OK}extensions:\n  aep:\n    lrp_id: gdpr\n    subprotocols:\n      caw:\n        validator: caw\n"
        );
        let r = checker().check_source(&good);
        assert_eq!(r.problems, Vec::new());
        let not_object = format!("{YAML_OK}extensions:\n  aep: gdpr\n");
        assert!(!checker().check_source(&not_object).ok());
        let bad_host = format!("{YAML_OK}extensions:\n  Aep-Host:\n    lrp_id: gdpr\n");
        assert!(!checker().check_source(&bad_host).ok());
    }

    #[test]
    fn missing_required_field_fails_schema() {
        let src = YAML_OK.replace("weight: 1.0\n", "");
        let r = checker().check_source(&src);
        assert!(r.problems.iter().any(|p| p.message.contains("weight")));
    }

    #[test]
    fn structured_guard_without_expr_closes_the_guard_wall() {
        let src = YAML_OK.replace("  guard: \"true\"\n", "  guard:\n    lang: gapdsl\n");
        let r = checker().check_source(&src);
        assert!(r
            .problems
            .iter()
            .any(|p| p.message.contains("wall gap:pattern:guard closed")));
    }

    #[test]
    fn multi_document_source_reads_every_instruction() {
        let other = YAML_OK.replace("id: pay.v1", "id: refund.v1");
        let src = format!("{YAML_OK}---\nkind: aep.caw.profile\nname: x\n---\n{other}");
        let r = checker().check_source(&src);
        assert_eq!(r.problems, Vec::new());
        assert_eq!(r.instructions.len(), 2);
        assert_eq!(r.skipped, 1);
    }

    #[test]
    fn source_without_instruction_fails() {
        let r = checker().check_source("kind: aep.caw.profile\nname: x\n");
        assert!(!r.ok());
        assert!(r.problems[0]
            .message
            .contains("no GAP instruction document"));
    }

    #[test]
    fn broken_json_is_a_parse_problem() {
        let r = checker().check_source("{\"address\": ");
        assert!(r.problems[0]
            .message
            .starts_with("JSON GAP source parse failed"));
    }

    #[test]
    fn block_scalars_check_like_the_kernel_reads_them() {
        let src = YAML_OK.replace(
            "  content: pay\n",
            "  content: |\n    Pay the invoice.\n    Name the ledger row.\n",
        );
        let r = checker().check_source(&src);
        assert_eq!(r.problems, Vec::new());
        let unknown = src.replace("  wrap: finance\n", "  wrap: finance\n  extra_key: bad\n");
        let r = checker().check_source(&unknown);
        assert!(!r.ok());
        assert!(r.problems.iter().any(|p| p.message.contains("extra_key")));
    }

    #[test]
    fn yaml_anchors_resolve() {
        let docs = read_documents("a: &x 1\nb: *x\n").unwrap_or_default();
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].value["b"], Value::from(1));
    }

    #[test]
    fn valid_gapdsl_guard_and_invariants_pass_check() {
        let src = YAML_OK.replace(
            "  guard: \"true\"\n",
            "  guard:\n    expr: \"wrap == \\\"finance\\\" && domain in allowed_domains\"\n    lang: gapdsl\n  invariants:\n    - expr: \"no_pii_detected\"\n      lang: gapdsl\n      severity: hard\n    - expr: \"no-smtp-mail-transport-libraries\"\n      severity: hard\n",
        );
        let r = checker().check_source(&src);
        assert_eq!(r.problems, Vec::new());
    }

    #[test]
    fn invalid_gapdsl_guard_or_invariant_fails_check() {
        let bad_guard = YAML_OK.replace(
            "  guard: \"true\"\n",
            "  guard:\n    expr: \"wrap = finance\"\n    lang: gapdsl\n",
        );
        let r = checker().check_source(&bad_guard);
        assert!(!r.ok());
        assert!(r
            .problems
            .iter()
            .any(|p| p.message.contains("gapdsl pattern.guard:")));

        let bad_inv = YAML_OK.replace(
            "  guard: \"true\"\n",
            "  guard: \"true\"\n  invariants:\n    - expr: \"(a == b\"\n      lang: gapdsl\n",
        );
        let r2 = checker().check_source(&bad_inv);
        assert!(!r2.ok());
        assert!(r2
            .problems
            .iter()
            .any(|p| p.message.contains("gapdsl pattern.invariants[0]:")));
    }
}
