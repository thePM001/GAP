# gapdsl Grammar, Typing and Evaluation Specification

**Language specification version:** v1.1  
**Aligned meta schema:** v1.3 (`schemas/gap-meta-schema-v1.3.json`)  
**Reference implementation:** `packages/gapdsl` (`0.1.0`)

`gapdsl` is the default expression language for GAP structured `pattern.guard` and `pattern.invariants` (`ConstraintExpression` where `lang` is `"gapdsl"` or omitted). This document defines the normative EBNF grammar, lexical rules, static typing rules and deterministic evaluation semantics.

The key words **MUST**, **MUST NOT**, **REQUIRED**, **SHOULD** and **MAY** in this document are to be interpreted as described in RFC 2119.

---

## 1. Resource Bounds

Every conforming `gapdsl` parser **MUST** enforce deterministic bounds on untrusted input:

- **GAPDSL-001:** Input source length **MUST NOT** exceed `8192` UTF-8 bytes.
- **GAPDSL-002:** Token count **MUST NOT** exceed `1024` tokens.
- **GAPDSL-003:** Expression nesting depth (parentheses, unary prefix chains and list literals) **MUST NOT** exceed `64` levels.
- **GAPDSL-004:** An empty or whitespace-only string **MUST** be rejected as a parse error.

---

## 2. Lexical Grammar (EBNF)

```ebnf
whitespace   = " " | "\t" | "\r" | "\n" ;

ident_start  = "A".."Z" | "a".."z" | "_" ;
ident_cont   = ident_start | "0".."9" | "-" ;
identifier   = ident_start , { ident_cont } ;   (* MUST NOT end with "-" *)

digits       = "0".."9" , { "0".."9" } ;
int_lit      = digits ;
float_lit    = digits , "." , digits ;

escape       = "\\" , ( "n" | "r" | "t" | "\\" | "\"" | "'" ) ;
dq_string    = "\"" , { escape | ? any char except '"' and '\' ? } , "\"" ;
sq_string    = "'"  , { escape | ? any char except "'" and '\' ? } , "'" ;
string_lit   = dq_string | sq_string ;

keyword      = "true" | "false" | "null" | "and" | "or" | "not" | "in" ;
```

### Lexical Disambiguation Rules

- **GAPDSL-005 (Hyphenated identifiers vs subtraction):** Identifiers **MAY** contain internal ASCII hyphens (`-`), such as `dynaep-forecast-lattice-gate` or `no-smtp-mail-transport-libraries`, so policy rule identifiers parse as single paths. An identifier **MUST NOT** end with `-`. Binary subtraction **MUST** separate `-` from a preceding identifier by whitespace (for example `limit - used`).
- **GAPDSL-006 (Reserved keywords):** The tokens `true`, `false`, `null`, `and`, `or`, `not` and `in` are reserved keywords and **MUST NOT** be parsed as identifiers.
- **GAPDSL-007 (Single-character logic/assignment operators forbidden):** Single `=`, `&` and `|` **MUST** be rejected with a parse error; equality is `==`, conjunction is `&&` (or `and`) and disjunction is `||` (or `or`).
- **GAPDSL-008 (Finite numbers only):** Integer literals **MUST** fit in signed 64-bit two's complement (`i64`). Float literals **MUST** parse as finite IEEE-754 binary64 (`f64`) values.

---

## 3. Expression Grammar (EBNF)

Precedence increases from top (`or_expr`) to bottom (`primary`). Binary operators at the same level associate left-to-right.

```ebnf
expr            = or_expr ;

or_expr         = and_expr , { ( "||" | "or" ) , and_expr } ;

and_expr        = equality_expr , { ( "&&" | "and" ) , equality_expr } ;

equality_expr   = comparison_expr , { ( "==" | "!=" ) , comparison_expr } ;

comparison_expr = additive_expr , { cmp_op , additive_expr } ;
cmp_op          = "<" | "<=" | ">" | ">=" | "in" | ( "not" , "in" ) ;

additive_expr   = mult_expr , { ( "+" | "-" ) , mult_expr } ;

mult_expr       = unary_expr , { ( "*" | "/" | "%" ) , unary_expr } ;

unary_expr      = ( "!" | "not" | "-" ) , unary_expr
                | primary ;

primary         = "true"
                | "false"
                | "null"
                | int_lit
                | float_lit
                | string_lit
                | field_path
                | list_lit
                | "(" , expr , ")" ;

field_path      = identifier , { "." , identifier } ;

list_lit        = "[" , [ expr , { "," , expr } , [ "," ] ] , "]" ;
```

### Operator Precedence Table (Lowest to Highest)

| Precedence | Category | Operators | Associativity |
| --- | --- | --- | --- |
| 1 (lowest) | Logical disjunction | `\|\|`, `or` | Left |
| 2 | Logical conjunction | `&&`, `and` | Left |
| 3 | Equality | `==`, `!=` | Left |
| 4 | Ordering and membership | `<`, `<=`, `>`, `>=`, `in`, `not in` | Left |
| 5 | Additive | `+`, `-` | Left |
| 6 | Multiplicative | `*`, `/`, `%` | Left |
| 7 (highest) | Unary prefix | `!`, `not`, `-` | Right |

---

## 4. Static Type System

`gapdsl` has six concrete types: `bool`, `int`, `float`, `string`, `null` and `list<T>` (with `any` as the element type of an empty list literal `[]`).

### Typing Rules

- **GAPDSL-009 (Identifier lookup):** A `field_path` `p` resolves to `TypeEnv[p]`. An unbound path **MUST** produce a `TypeError`.
- **GAPDSL-010 (Homogeneous lists):** All elements of a `list_lit` **MUST** have compatible types (`int` and `float` widen to `float`). Mixed incompatible elements (such as `[1, "two"]`) **MUST** produce a `TypeError`.
- **GAPDSL-011 (Logical operators):** `!` / `not`, `&&` / `and` and `||` / `or` **MUST** require `bool` operands and produce `bool`.
- **GAPDSL-012 (Equality):** `==` and `!=` accept matching types, numeric (`int`/`float`) pairs or any value compared with `null`. Equality yields `bool`. Cross-kind comparisons (such as `int == string`) **MUST** fail type checking.
- **GAPDSL-013 (Ordering):** `<`, `<=`, `>`, `>=` accept numeric (`int`/`float`) pairs or `string` pairs and produce `bool`.
- **GAPDSL-014 (Membership):** `x in y` and `x not in y` accept either `x: T, y: list<T>` (compatible types) or `x: string, y: string` (substring check) and produce `bool`.
- **GAPDSL-015 (Arithmetic):** `+` accepts numeric pairs or `string` pairs (concatenation); `-`, `*` and `/` accept numeric pairs (`int` with `int` yields `int`, any `float` widens to `float`); `%` accepts `int` pairs and yields `int`; unary `-` accepts `int` or `float`.

---

## 5. Deterministic Evaluation Semantics

`gapdsl` evaluation is pure, deterministic and side-effect free:

- **GAPDSL-016 (DENY on miss for unbound bindings):** Evaluating a `field_path` absent from `EvalContext` **MUST** return `EvalError::UnboundIdentifier` and **MUST NOT** coerce to `false` or `null`.
- **GAPDSL-017 (Short-circuit boolean logic):** `a && b` evaluates `a` first; when `a` is `false`, `b` is skipped and the result is `false`. `a || b` evaluates `a` first; when `a` is `true`, `b` is skipped and the result is `true`.
- **GAPDSL-018 (Checked arithmetic):** Integer division or remainder by `0` **MUST** return `EvalError::DivisionByZero`. Signed 64-bit overflow (including `-i64::MIN`) **MUST** return `EvalError::IntegerOverflow`. Any `NaN` or infinite float result **MUST** return `EvalError::NonFiniteFloat`.
- **GAPDSL-019 (Guard and invariant result type):** Evaluating a guard or invariant via `evaluate_bool` **MUST** require the resulting value to be `Value::Bool`; any other value **MUST** return `EvalError::TypeMismatch`.
- **GAPDSL-020 (Load-time validation):** `gapc check` **MUST** parse every structured `pattern.guard` and `pattern.invariants` `ConstraintExpression` whose `lang` is `"gapdsl"` or omitted using `gapdsl::parse`, rejecting any syntax error at Layer 2 before an instruction loads.

---

## 6. Conformance Verification

Run the `gapdsl` conformance suite from `packages/`:

```
cargo test --locked -p gapdsl --test conformance
```
