# gapdsl 0.1.0

## What it is

This package is the parser, static type checker and deterministic evaluator for `gapdsl`, the default expression language of GAP guards and structured invariants. It uses the Rust standard library with no external dependencies.

## Place in GAP

`gapdsl` sits inside Layer 2 (`gapc check`) and Layer 3 (`pattern.guard` and `pattern.invariants`) of section 03 in the root README, Write. Check. Admit. `gapc` invokes `gapdsl::parse` on every structured `ConstraintExpression` whose `lang` is `gapdsl` or omitted.

## What ships

- A bounded lexer and recursive-descent parser (`parse`) for the full `gapdsl` EBNF grammar with byte-span diagnostics.
- A static type checker (`check_types`, `Type`, `TypeEnv`) that validates operand types, list homogeneity, membership checks and variable bindings.
- A deterministic evaluator (`evaluate`, `evaluate_bool`, `Value`, `EvalContext`) with short-circuit boolean logic, checked integer arithmetic and refusal of unbound identifiers.
- A conformance suite under `packages/gapdsl/tests/conformance.rs` covering every real GAP and AEP reference expression, precedence rules, type rules, runtime errors and input bounds.

## Interfaces

The library exposes `parse`, `check_types`, `evaluate`, `evaluate_bool`, the AST types `Expr`, `BinaryOp`, `UnaryOp` and `Span`, the typing types `Type`, `TypeEnv` and `TypeError`, the runtime types `Value`, `EvalContext` and `EvalError` plus the resource bounds `MAX_SOURCE_LEN`, `MAX_TOKENS` and `MAX_DEPTH`.

## Limits

This package parses, type-checks and evaluates single `gapdsl` expressions against caller-supplied environments. It has no I/O, no network access, no clock reads and no side effects. External languages named in the schema (`rego`, `cel` and free-form `expr`) are outside this package.

## Run and test

From the folder `packages`:

```
cargo test --locked -p gapdsl
cargo clippy --locked -p gapdsl --all-targets
```

## Related documents

- [docs/GAPDSL-GRAMMAR.md](../../docs/GAPDSL-GRAMMAR.md) for the normative EBNF grammar, typing rules and evaluation semantics.
- [docs/GAP-LANGUAGE-SPEC.md](../../docs/GAP-LANGUAGE-SPEC.md) for the normative GAP language specification.
- [packages/gapc/README.md](../gapc/README.md) for load-time `gapdsl` validation in `gapc check`.
- [VERSIONING.md](../../VERSIONING.md) for the version policy that tracks this package.
