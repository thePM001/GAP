#![forbid(unsafe_code)]
//! `gap-vgraph`: CLI for checking, canonicalizing and digesting Visual GAP topologies.

use std::env;
use std::fs;
use std::process::ExitCode;

use gap_vgraph::{
    canonical_topology_digest, emit_topology_gap, parse_topology_gap, verify_topology_collect_all,
    VERSION, VGRAPH_SCHEMA_ID,
};

fn usage() {
    eprintln!(
        "usage: gap-vgraph <check|canonical|digest|version> [file.gap]\n\
         commands:\n\
         \x20 check <file>      parse and run collect-all static verification\n\
         \x20 canonical <file>  parse, verify and print canonical .gap source\n\
         \x20 digest <file>     parse, verify and print deterministic SHA-256 digest\n\
         \x20 version           print gap-vgraph version and schema identifier"
    );
}

fn load_and_verify(path: &str) -> Result<(gap_vgraph::VisualTopology, String), ExitCode> {
    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {path}: {e}");
            return Err(ExitCode::from(2));
        }
    };
    let topo = match parse_topology_gap(&source) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("deny: parse error in {path}: {e}");
            return Err(ExitCode::from(1));
        }
    };
    if let Err(violations) = verify_topology_collect_all(&topo) {
        for v in &violations {
            eprintln!("deny: {v}");
        }
        return Err(ExitCode::from(1));
    }
    let digest = canonical_topology_digest(&topo);
    Ok((topo, digest))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let Some(cmd) = args.get(1).map(String::as_str) else {
        usage();
        return ExitCode::from(2);
    };
    match cmd {
        "version" | "--version" => {
            println!("gap-vgraph {VERSION} schema={VGRAPH_SCHEMA_ID}");
            ExitCode::SUCCESS
        }
        "check" => {
            let Some(path) = args.get(2) else {
                usage();
                return ExitCode::from(2);
            };
            match load_and_verify(path) {
                Ok((topo, digest)) => {
                    println!(
                        "ok {path} topology={} units={} wires={} digest={digest}",
                        topo.header.topology_id,
                        topo.nodes.len(),
                        topo.edges.len()
                    );
                    ExitCode::SUCCESS
                }
                Err(code) => code,
            }
        }
        "canonical" => {
            let Some(path) = args.get(2) else {
                usage();
                return ExitCode::from(2);
            };
            match load_and_verify(path) {
                Ok((topo, _)) => {
                    print!("{}", emit_topology_gap(&topo));
                    ExitCode::SUCCESS
                }
                Err(code) => code,
            }
        }
        "digest" => {
            let Some(path) = args.get(2) else {
                usage();
                return ExitCode::from(2);
            };
            match load_and_verify(path) {
                Ok((_, digest)) => {
                    println!("{digest}");
                    ExitCode::SUCCESS
                }
                Err(code) => code,
            }
        }
        _ => {
            usage();
            ExitCode::from(2)
        }
    }
}
