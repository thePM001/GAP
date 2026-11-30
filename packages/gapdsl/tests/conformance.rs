// gapdsl conformance suite.
// Covers the real GAP and AEP reference expressions, operator precedence, static typing,
// deterministic evaluation, short-circuit rules, resource bounds and malformed syntax rejection.

use gapdsl::{
    check_types, evaluate, evaluate_bool, parse, BinaryOp, EvalContext, EvalError, Expr, Type,
    TypeEnv, UnaryOp, Value, MAX_DEPTH, MAX_SOURCE_LEN, MAX_TOKENS,
};

#[test]
fn real_gap_and_aep_fixture_expressions_parse() {
    let corpus = [
        "true",
        "false",
        "wrap == finance",
        "deployment_attempt",
        "no_pii_detected",
        "no_secrets_detected",
        "no_injection_patterns",
        "binds_to_localhost_only",
        "no_forbidden_unicode",
        "no_em_dashes",
        "no_en_dashes",
        "no_oxford_comma",
        "human_approval_required == true",
        "silent_build == false",
        "domain in allowed_domains",
        "raw_ip == false",
        "staging_url_in_production == false",
        "rollback_plan_exists == true",
        "evidence_ledger_verified == true",
        "docker_image_includes_noship == false",
        "npm_publish_includes_noship == false",
        "public_github_push_includes_noship == false",
        "dynaep-forecast-lattice-gate",
        "dynaep-observers-lattice-gate",
        "lattice-channel-only-transport",
        "no-smtp-mail-transport-libraries",
        "ucb-auth-required",
        "wasm-sandbox-lattice-socket",
    ];
    for src in corpus {
        let ast = parse(src);
        assert!(
            ast.is_ok(),
            "failed to parse corpus expression '{src}': {ast:?}"
        );
    }
}

#[test]
fn hyphenated_identifier_and_spaced_subtraction_stay_unambiguous() {
    let ident = parse("no-smtp-mail-transport-libraries").unwrap();
    assert_eq!(
        ident,
        Expr::Path(vec![String::from("no-smtp-mail-transport-libraries")])
    );

    let sub = parse("limit - used").unwrap();
    assert_eq!(
        sub,
        Expr::Binary {
            op: BinaryOp::Sub,
            left: Box::new(Expr::Path(vec![String::from("limit")])),
            right: Box::new(Expr::Path(vec![String::from("used")])),
        }
    );

    let neg = parse("-42").unwrap();
    assert_eq!(
        neg,
        Expr::Unary {
            op: UnaryOp::Neg,
            expr: Box::new(Expr::Int(42)),
        }
    );
}

#[test]
fn operator_precedence_and_associativity() {
    let expr = parse("a || b && c == d + e * f").unwrap();
    let mut ctx = EvalContext::new();
    ctx.bind_bool("a", false);
    ctx.bind_bool("b", true);
    ctx.bind_int("c", 14);
    ctx.bind_int("d", 2);
    ctx.bind_int("e", 3);
    ctx.bind_int("f", 4);
    assert_eq!(evaluate_bool(&expr, &ctx), Ok(true));

    let grouped = parse("(a || b) && (c == (d + e) * f)").unwrap();
    ctx.bind_int("c", 20);
    assert_eq!(evaluate_bool(&grouped, &ctx), Ok(true));

    let left_assoc = parse("10 - 3 - 2").unwrap();
    assert_eq!(evaluate(&left_assoc, &ctx), Ok(Value::Int(5)));
}

#[test]
fn keyword_and_symbol_boolean_operators_match() {
    let sym = parse("!blocked && (role == \"ops\" || role == \"admin\")").unwrap();
    let kw = parse("not blocked and (role == 'ops' or role == 'admin')").unwrap();
    let mut ctx = EvalContext::new();
    ctx.bind_bool("blocked", false);
    ctx.bind_str("role", "ops");
    assert_eq!(evaluate_bool(&sym, &ctx), Ok(true));
    assert_eq!(evaluate_bool(&kw, &ctx), Ok(true));

    ctx.bind_bool("blocked", true);
    assert_eq!(evaluate_bool(&sym, &ctx), Ok(false));
    assert_eq!(evaluate_bool(&kw, &ctx), Ok(false));
}

#[test]
fn membership_in_and_not_in_work_on_lists_and_strings() {
    let list_in = parse("domain in allowed_domains").unwrap();
    let list_not_in = parse("domain not in blocked_domains").unwrap();
    let sub_in = parse("\"finance\" in request.action_path").unwrap();

    let mut ctx = EvalContext::new();
    ctx.bind_str("domain", "com.example.finance");
    ctx.bind(
        "allowed_domains",
        Value::List(vec![
            Value::Str(String::from("com.example.finance")),
            Value::Str(String::from("com.example.ops")),
        ]),
    );
    ctx.bind(
        "blocked_domains",
        Value::List(vec![Value::Str(String::from("com.example.untrusted"))]),
    );
    ctx.bind_str("request.action_path", "finance/pay");

    assert_eq!(evaluate_bool(&list_in, &ctx), Ok(true));
    assert_eq!(evaluate_bool(&list_not_in, &ctx), Ok(true));
    assert_eq!(evaluate_bool(&sub_in, &ctx), Ok(true));

    let literal_list = parse("status in [\"approved\", \"signed\"]").unwrap();
    ctx.bind_str("status", "draft");
    assert_eq!(evaluate_bool(&literal_list, &ctx), Ok(false));
    ctx.bind_str("status", "signed");
    assert_eq!(evaluate_bool(&literal_list, &ctx), Ok(true));
}

#[test]
fn static_type_checker_accepts_valid_and_rejects_mismatched_expressions() {
    let mut env = TypeEnv::new();
    env.bind("human_approval_required", Type::Bool);
    env.bind("domain", Type::Str);
    env.bind("allowed_domains", Type::List(Box::new(Type::Str)));
    env.bind("tokens", Type::Int);
    env.bind("cost", Type::Float);
    env.bind("request.wrap", Type::Str);

    let ok_expr = parse(
        "human_approval_required == true && domain in allowed_domains && tokens <= 30000 && cost < 0.50 && request.wrap != null",
    )
    .unwrap();
    assert_eq!(check_types(&ok_expr, &env), Ok(Type::Bool));

    let bad_cmp = parse("tokens == \"30000\"").unwrap();
    assert!(check_types(&bad_cmp, &env).is_err());

    let bad_in = parse("tokens in allowed_domains").unwrap();
    assert!(check_types(&bad_in, &env).is_err());

    let bad_logic = parse("tokens && true").unwrap();
    assert!(check_types(&bad_logic, &env).is_err());

    let unbound = parse("unknown_flag == true").unwrap();
    assert!(check_types(&unbound, &env).is_err());

    let heterogeneous = parse("[1, \"two\"]").unwrap();
    assert!(check_types(&heterogeneous, &env).is_err());
}

#[test]
fn evaluation_refuses_unbound_identifiers_and_runtime_faults() {
    let ctx = EvalContext::new();
    let unbound = parse("no_pii_detected").unwrap();
    assert_eq!(
        evaluate_bool(&unbound, &ctx),
        Err(EvalError::UnboundIdentifier(String::from(
            "no_pii_detected"
        )))
    );

    let div_zero = parse("10 / 0").unwrap();
    assert_eq!(evaluate(&div_zero, &ctx), Err(EvalError::DivisionByZero));

    let rem_zero = parse("10 % 0").unwrap();
    assert_eq!(evaluate(&rem_zero, &ctx), Err(EvalError::DivisionByZero));

    let non_bool = parse("1 + 2").unwrap();
    assert!(matches!(
        evaluate_bool(&non_bool, &ctx),
        Err(EvalError::TypeMismatch(_))
    ));
}

#[test]
fn logical_operators_short_circuit_deterministically() {
    let mut ctx = EvalContext::new();
    ctx.bind_bool("ready", false);
    let expr = parse("ready && missing_right_flag").unwrap();
    assert_eq!(evaluate_bool(&expr, &ctx), Ok(false));

    ctx.bind_bool("ready", true);
    let or_expr = parse("ready || missing_right_flag").unwrap();
    assert_eq!(evaluate_bool(&or_expr, &ctx), Ok(true));
}

#[test]
fn string_escapes_and_dotted_paths_evaluate() {
    let expr = parse("request.header == \"line1\\nline2\"").unwrap();
    let mut ctx = EvalContext::new();
    ctx.bind_str("request.header", "line1\nline2");
    assert_eq!(evaluate_bool(&expr, &ctx), Ok(true));
}

#[test]
fn malformed_syntax_and_resource_bounds_are_rejected() {
    let invalid = [
        "",
        "   ",
        "a = b",
        "a & b",
        "a | b",
        "(a == b",
        "a == b)",
        "[1, 2",
        "\"unterminated",
        "\"bad\\qescape\"",
        "a.",
        "a..b",
        "foo-",
        "a == ",
        "== b",
        "a b",
    ];
    for src in invalid {
        assert!(parse(src).is_err(), "expected parse error for '{src}'");
    }

    let deep = format!(
        "{}true{}",
        "(".repeat(MAX_DEPTH + 2),
        ")".repeat(MAX_DEPTH + 2)
    );
    assert!(parse(&deep).is_err());

    let huge = "a".repeat(MAX_SOURCE_LEN + 1);
    assert!(parse(&huge).is_err());

    let many_tokens = vec!["1"; MAX_TOKENS / 2 + 5].join(" + ");
    assert!(parse(&many_tokens).is_err());
}
