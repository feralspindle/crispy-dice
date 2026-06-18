use ttrpg_dice_engine::parser::{ast::*, parse, MAX_DICE_COUNT, MAX_DICE_SIDES};

#[test]
fn parse_literal() {
    let expr = parse("42").unwrap();
    assert_eq!(expr, DiceExpr::Literal(42));
}

#[test]
fn parse_simple_dice() {
    let expr = parse("2d6").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 2,
            sides: DiceSides::Numeric(6),
            modifiers: vec![],
        })
    );
}

#[test]
fn parse_bare_d20() {
    let expr = parse("d20").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 1,
            sides: DiceSides::Numeric(20),
            modifiers: vec![],
        })
    );
}

#[test]
fn parse_add_expression() {
    let expr = parse("d20+5").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Add(
            Box::new(DiceExpr::Dice(DiceNode {
                count: 1,
                sides: DiceSides::Numeric(20),
                modifiers: vec![]
            })),
            Box::new(DiceExpr::Literal(5)),
        )
    );
}

#[test]
fn parse_keep_highest() {
    let expr = parse("4d6kh3").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 4,
            sides: DiceSides::Numeric(6),
            modifiers: vec![DiceModifier::KeepHighest(3)],
        })
    );
}

#[test]
fn parse_bare_k_means_keep_highest() {
    let expr = parse("4d6k3").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 4,
            sides: DiceSides::Numeric(6),
            modifiers: vec![DiceModifier::KeepHighest(3)],
        })
    );
}

#[test]
fn parse_keep_lowest() {
    let expr = parse("4d6kl1").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 4,
            sides: DiceSides::Numeric(6),
            modifiers: vec![DiceModifier::KeepLowest(1)],
        })
    );
}

#[test]
fn parse_drop_highest() {
    let expr = parse("4d6dh1").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 4,
            sides: DiceSides::Numeric(6),
            modifiers: vec![DiceModifier::DropHighest(1)],
        })
    );
}

#[test]
fn parse_drop_lowest() {
    let expr = parse("4d6dl1").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 4,
            sides: DiceSides::Numeric(6),
            modifiers: vec![DiceModifier::DropLowest(1)],
        })
    );
}

#[test]
fn parse_fate_dice() {
    let expr = parse("4dF").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 4,
            sides: DiceSides::Fate,
            modifiers: vec![],
        })
    );
}

#[test]
fn parse_fate_lowercase() {
    let expr = parse("4df").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 4,
            sides: DiceSides::Fate,
            modifiers: vec![],
        })
    );
}

#[test]
fn parse_percentile() {
    let expr = parse("d%").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 1,
            sides: DiceSides::Percentile,
            modifiers: vec![],
        })
    );
}

#[test]
fn parse_explode_on_max() {
    let expr = parse("2d6!").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 2,
            sides: DiceSides::Numeric(6),
            modifiers: vec![DiceModifier::ExplodeOnMax],
        })
    );
}

#[test]
fn parse_explode_compounding() {
    let expr = parse("2d6!!").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 2,
            sides: DiceSides::Numeric(6),
            modifiers: vec![DiceModifier::ExplodeCompounding],
        })
    );
}

#[test]
fn parse_success_count_gt() {
    let expr = parse("5d10>5").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 5,
            sides: DiceSides::Numeric(10),
            modifiers: vec![DiceModifier::CountSuccess(ComparePoint {
                op: CompareOp::Gt,
                value: 5
            })],
        })
    );
}

#[test]
fn parse_reroll_once() {
    let expr = parse("2d6ro1").unwrap();
    assert_eq!(
        expr,
        DiceExpr::Dice(DiceNode {
            count: 2,
            sides: DiceSides::Numeric(6),
            modifiers: vec![DiceModifier::RerollOnce(ComparePoint {
                op: CompareOp::Eq,
                value: 1
            })],
        })
    );
}

#[test]
fn parse_negation() {
    let expr = parse("-5").unwrap();
    assert_eq!(expr, DiceExpr::Neg(Box::new(DiceExpr::Literal(5))));
}

#[test]
fn parse_parentheses() {
    let expr = parse("(d6+2)*3").unwrap();
    assert!(matches!(expr, DiceExpr::Mul(_, _)));
}

#[test]
fn parse_complex() {
    parse("4d6kh3+2d8-3").unwrap();
}

#[test]
fn parse_case_insensitive_dice() {
    parse("2D6").unwrap();
    parse("4D6KH3").unwrap();
}

#[test]
fn parse_error_invalid_sides() {
    assert!(parse("2d0").is_err());
}

// ---- Input validation limits ----

#[test]
fn parse_error_dice_count_too_large() {
    let over = format!("{}d6", MAX_DICE_COUNT + 1);
    assert!(
        parse(&over).is_err(),
        "count > MAX_DICE_COUNT should be rejected"
    );
}

#[test]
fn parse_error_dice_sides_too_large() {
    let over = format!("d{}", MAX_DICE_SIDES + 1);
    assert!(
        parse(&over).is_err(),
        "sides > MAX_DICE_SIDES should be rejected"
    );
}

#[test]
fn parse_at_max_count_is_ok() {
    let notation = format!("{}d6", MAX_DICE_COUNT);
    assert!(parse(&notation).is_ok());
}

#[test]
fn parse_at_max_sides_is_ok() {
    let notation = format!("d{}", MAX_DICE_SIDES);
    assert!(parse(&notation).is_ok());
}

#[test]
fn parse_error_number_overflow() {
    // A number that exceeds i64::MAX cannot be parsed.
    assert!(parse("99999999999999999999999d6").is_err());
    assert!(parse("d99999999999999999999999").is_err());
}

#[test]
fn parse_error_negative_explosion_threshold() {
    // !<-1 produces a negative compare point; the cast to u32 must be rejected.
    assert!(parse("2d6!<-1").is_err());
}

#[test]
fn parse_error_zero_count() {
    assert!(parse("0d6").is_err());
}

#[test]
fn parse_negative_dice_is_negation() {
    let expr = parse("-1d6").unwrap();
    assert!(matches!(expr, DiceExpr::Neg(_)));
}

// ---- Display / round-trip ----

fn round_trips(notation: &str) {
    let expr = parse(notation).unwrap_or_else(|e| panic!("parse({notation:?}) failed: {e}"));
    let displayed = expr.to_string();
    let reparsed = parse(&displayed).unwrap_or_else(|e| {
        panic!("re-parse of displayed {displayed:?} (from {notation:?}) failed: {e}")
    });
    assert_eq!(
        expr, reparsed,
        "round-trip mismatch: {notation:?} → {displayed:?} → different AST"
    );
}

#[test]
fn display_literal() {
    assert_eq!(parse("42").unwrap().to_string(), "42");
}

#[test]
fn display_bare_d6() {
    // count=1 is omitted in canonical form
    assert_eq!(parse("d6").unwrap().to_string(), "d6");
    assert_eq!(parse("1d6").unwrap().to_string(), "d6");
}

#[test]
fn display_multi_dice() {
    assert_eq!(parse("4d6").unwrap().to_string(), "4d6");
}

#[test]
fn display_fate_dice() {
    assert_eq!(parse("4dF").unwrap().to_string(), "4dF");
}

#[test]
fn display_percentile() {
    assert_eq!(parse("d%").unwrap().to_string(), "d%");
}

#[test]
fn display_keep_highest() {
    assert_eq!(parse("4d6kh3").unwrap().to_string(), "4d6kh3");
}

#[test]
fn display_keep_lowest() {
    assert_eq!(parse("4d6kl1").unwrap().to_string(), "4d6kl1");
}

#[test]
fn display_drop_highest() {
    assert_eq!(parse("4d6dh1").unwrap().to_string(), "4d6dh1");
}

#[test]
fn display_drop_lowest() {
    assert_eq!(parse("4d6dl1").unwrap().to_string(), "4d6dl1");
}

#[test]
fn display_explode_on_max() {
    assert_eq!(parse("2d6!").unwrap().to_string(), "2d6!");
}

#[test]
fn display_explode_gte() {
    assert_eq!(parse("2d6!>=5").unwrap().to_string(), "2d6!>=5");
}

#[test]
fn display_explode_compounding() {
    assert_eq!(parse("2d6!!").unwrap().to_string(), "2d6!!");
}

#[test]
fn display_success_count() {
    assert_eq!(parse("5d10>5").unwrap().to_string(), "5d10>5");
}

#[test]
fn display_reroll_once() {
    assert_eq!(parse("2d6ro1").unwrap().to_string(), "2d6ro1");
}

#[test]
fn display_reroll_always() {
    assert_eq!(parse("3d6r1").unwrap().to_string(), "3d6r1");
}

#[test]
fn display_min_value() {
    assert_eq!(parse("4d6mi2").unwrap().to_string(), "4d6mi2");
}

#[test]
fn display_max_value() {
    assert_eq!(parse("4d6ma5").unwrap().to_string(), "4d6ma5");
}

#[test]
fn display_add() {
    assert_eq!(parse("d20+5").unwrap().to_string(), "d20+5");
}

#[test]
fn display_sub() {
    assert_eq!(parse("2d8-3").unwrap().to_string(), "2d8-3");
}

#[test]
fn display_mul_literal() {
    assert_eq!(parse("3*d6").unwrap().to_string(), "3*d6");
}

#[test]
fn display_negation() {
    assert_eq!(parse("-d6").unwrap().to_string(), "-d6");
}

#[test]
fn display_neg_of_add_gets_parens() {
    let expr = parse("-(d6+2)").unwrap();
    let s = expr.to_string();
    assert_eq!(s, "-(d6+2)");
    round_trips("-(d6+2)");
}

#[test]
fn display_sub_right_add_gets_parens() {
    let expr = parse("d20-(d4+2)").unwrap();
    let s = expr.to_string();
    assert_eq!(s, "d20-(d4+2)");
    round_trips("d20-(d4+2)");
}

#[test]
fn display_mul_of_add_gets_parens() {
    let expr = parse("(d6+2)*3").unwrap();
    let s = expr.to_string();
    assert_eq!(s, "(d6+2)*3");
    round_trips("(d6+2)*3");
}

#[test]
fn round_trip_4d6kh3() {
    round_trips("4d6kh3");
}

#[test]
fn round_trip_complex() {
    round_trips("4d6kh3+2d8-3");
}

#[test]
fn round_trip_fate() {
    round_trips("4dF");
}

#[test]
fn round_trip_success_count() {
    round_trips("5d10>5");
}
