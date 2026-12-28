# GAP documents

This folder contains the documents of the GAP tree. The root README describes the language and these documents carry the detail.

## Current documents

| Document | Subject |
| --- | --- |
| [GAP-LANGUAGE-SPEC.md](GAP-LANGUAGE-SPEC.md) | Normative GAP language specification v1.1 (RFC 2119) with requirement-to-test traceability |
| [GAPDSL-GRAMMAR.md](GAPDSL-GRAMMAR.md) | Normative `gapdsl` EBNF grammar, static typing rules and deterministic evaluation semantics |
| [VISUAL-GAP.md](VISUAL-GAP.md) | Visual GAP (gap.aep.vgraph.v1) MIMO-FSM capability topology IR specification and runtime lowering |
| [FILE-FORMAT.md](FILE-FORMAT.md) | The rules of a GAP file: extension, encoding, syntax, documents and host data |
| [LIVE-EVALUATION.md](LIVE-EVALUATION.md) | How a Base Node of AEP judges an action against GAP instructions, with the kernel pulse, the derived ledger and the trust bundle |
| [GAP-AND-AEP.md](GAP-AND-AEP.md) | Where the GAP tree and the AEP tree meet, with the default sandbox profile for a coding agent |
| [GAP-AND-CONSTRAINED-DECODING.md](GAP-AND-CONSTRAINED-DECODING.md) | Layer 1 of GAP and a comparison with dottxt |
| [kernel-json-wrap.md](kernel-json-wrap.md) | The JSON skin of kernel policies and how a wall binds to a wrap or a prefix |

## Dated analyses

The two documents below are analyses of this tree against an earlier AEP release. They are kept as a record and they do not describe the tree of today. The root README and the current documents above take precedence wherever they differ.

| Document | Subject | Written against |
| --- | --- | --- |
| [CLASSIC-GAP-VS-AEP-2.8.5.md](CLASSIC-GAP-VS-AEP-2.8.5.md) | A fit analysis of the public tree with the holes it named | AEP 2.8.5 |
| [GAP-OSS-AEP-285-COMPLIANCE-AND-ENVELOPE.md](GAP-OSS-AEP-285-COMPLIANCE-AND-ENVELOPE.md) | A comparison of the instructions and of the validation envelope | AEP 2.8.5 |

## Documents outside this folder

- [The root README](../README.md) with the language, the quick start and the seven sections of the GAP page.
- [VERSIONING.md](../VERSIONING.md) with the version rules.
- [CHANGELOG.md](../CHANGELOG.md) with the dated changes.
- The README of each package under `packages/` and [the README of the schemas](../schemas/README.md).
