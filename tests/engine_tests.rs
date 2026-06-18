use ttrpg_dice_engine::{
    distribution,
    engine::{convolution::*, SeededRng},
    eval_expr, parse, roll, EngineError,
};

// ---- Roll engine ----

#[test]
fn roll_d6_in_range() {
    let mut rng = SeededRng::new(42);
    let expr = parse("d6").unwrap();
    for _ in 0..100 {
        let bd = eval_expr(&expr, &mut rng);
        let v = bd.value();
        assert!((1..=6).contains(&v), "d6 out of range: {v}");
    }
}

#[test]
fn roll_4d6kh3_in_range() {
    let mut rng = SeededRng::new(99);
    let expr = parse("4d6kh3").unwrap();
    for _ in 0..50 {
        let bd = eval_expr(&expr, &mut rng);
        let v = bd.value();
        assert!((3..=18).contains(&v), "4d6kh3 out of range: {v}");
    }
}

#[test]
fn roll_fate_dice_in_range() {
    let mut rng = SeededRng::new(7);
    let expr = parse("4dF").unwrap();
    for _ in 0..100 {
        let bd = eval_expr(&expr, &mut rng);
        let v = bd.value();
        assert!((-4..=4).contains(&v), "4dF out of range: {v}");
    }
}

#[test]
fn roll_success_count_in_range() {
    let mut rng = SeededRng::new(13);
    let expr = parse("5d10>5").unwrap();
    for _ in 0..50 {
        let bd = eval_expr(&expr, &mut rng);
        let v = bd.value();
        assert!(
            (0..=5).contains(&v),
            "5d10>5 success count out of range: {v}"
        );
    }
}

#[test]
fn roll_percentile_in_range() {
    let mut rng = SeededRng::new(0);
    let expr = parse("d%").unwrap();
    for _ in 0..50 {
        let bd = eval_expr(&expr, &mut rng);
        let v = bd.value();
        assert!((1..=100).contains(&v), "d% out of range: {v}");
    }
}

#[test]
fn roll_modifier_addition() {
    let mut rng = SeededRng::new(5);
    let expr = parse("d20+5").unwrap();
    for _ in 0..50 {
        let v = eval_expr(&expr, &mut rng).value();
        assert!((6..=25).contains(&v), "d20+5 out of range: {v}");
    }
}

#[test]
fn seeded_roll_is_deterministic() {
    let expr = parse("4d6kh3").unwrap();
    let mut rng1 = SeededRng::new(12345);
    let mut rng2 = SeededRng::new(12345);
    let v1 = eval_expr(&expr, &mut rng1).value();
    let v2 = eval_expr(&expr, &mut rng2).value();
    assert_eq!(v1, v2);
}

#[test]
fn roll_result_includes_distribution_position() {
    let mut rng = SeededRng::new(1);
    let result = roll("2d6", &mut rng).unwrap();
    let pos = result.distribution_position;
    assert!(pos.percentile_rank > 0.0 && pos.percentile_rank <= 100.0);
    assert!(
        (pos.mean - 7.0).abs() < 0.01,
        "2d6 mean should be 7.0, got {}",
        pos.mean
    );
}

// ---- Probability engine ----

#[test]
fn d6_distribution_mean() {
    let dist = distribution("d6").unwrap();
    assert!(
        (dist.mean - 3.5).abs() < 1e-10,
        "d6 mean should be 3.5, got {}",
        dist.mean
    );
}

#[test]
fn d6_distribution_pmf_sum() {
    let dist = distribution("d6").unwrap();
    let sum: f64 = dist.pmf.iter().map(|op| op.probability).sum();
    assert!(
        (sum - 1.0).abs() < 1e-10,
        "d6 PMF should sum to 1.0, got {sum}"
    );
}

#[test]
fn d6_distribution_uniform() {
    let dist = distribution("d6").unwrap();
    let expected_p = 1.0 / 6.0;
    for op in &dist.pmf {
        assert!(
            (op.probability - expected_p).abs() < 1e-10,
            "d6 each face should have prob 1/6, got {}",
            op.probability
        );
    }
}

#[test]
fn two_d6_distribution() {
    let dist = distribution("2d6").unwrap();
    assert_eq!(dist.min, 2);
    assert_eq!(dist.max, 12);
    assert!(
        (dist.mean - 7.0).abs() < 1e-10,
        "2d6 mean should be 7.0, got {}",
        dist.mean
    );
    // 7 should be the most likely outcome
    let mode = dist
        .pmf
        .iter()
        .max_by(|a, b| a.probability.partial_cmp(&b.probability).unwrap())
        .unwrap();
    assert_eq!(mode.outcome, 7, "2d6 mode should be 7");
}

#[test]
fn d20_plus_5_distribution() {
    let dist = distribution("d20+5").unwrap();
    assert_eq!(dist.min, 6);
    assert_eq!(dist.max, 25);
    assert!(
        (dist.mean - 15.5).abs() < 1e-10,
        "d20+5 mean should be 15.5, got {}",
        dist.mean
    );
}

#[test]
fn fate_dice_distribution() {
    let dist = distribution("4dF").unwrap();
    assert_eq!(dist.min, -4);
    assert_eq!(dist.max, 4);
    assert!(
        (dist.mean - 0.0).abs() < 1e-10,
        "4dF mean should be 0.0, got {}",
        dist.mean
    );
}

#[test]
fn keep_highest_3_of_4d6_distribution() {
    let dist = distribution("4d6kh3").unwrap();
    assert_eq!(dist.min, 3);
    assert_eq!(dist.max, 18);
    assert!(
        dist.mean > 12.0 && dist.mean < 12.5,
        "4d6kh3 mean should be ~12.24, got {}",
        dist.mean
    );
    let sum: f64 = dist.pmf.iter().map(|op| op.probability).sum();
    assert!((sum - 1.0).abs() < 1e-6, "4d6kh3 PMF sum = {sum}");
}

#[test]
fn success_count_distribution() {
    let dist = distribution("5d10>5").unwrap();
    assert_eq!(dist.min, 0);
    assert_eq!(dist.max, 5);
    assert!(
        (dist.mean - 2.5).abs() < 0.01,
        "5d10>5 mean should be 2.5, got {}",
        dist.mean
    );
}

#[test]
fn distribution_position_for_known_value() {
    let dist = distribution("2d6").unwrap();
    let pos = dist.position_of(7);
    assert!(
        (pos.outcome_probability - 6.0 / 36.0).abs() < 1e-6,
        "P(2d6=7) should be 6/36, got {}",
        pos.outcome_probability
    );
    assert!(
        (pos.cumulative_probability - 21.0 / 36.0).abs() < 1e-6,
        "P(2d6<=7) should be 21/36, got {}",
        pos.cumulative_probability
    );
    assert!(
        pos.z_score.abs() < 0.1,
        "z-score of mean should be near 0, got {}",
        pos.z_score
    );
}

// ---- Error paths ----

#[test]
fn distribution_too_complex_for_rng_multiplication() {
    // (d6) * (d8) — both sides are random; exact distribution is unsupported.
    let err = distribution("(d6)*(d8)").unwrap_err();
    assert!(matches!(err, EngineError::TooComplex));
}

#[test]
fn distribution_too_complex_for_large_keep_drop() {
    // keep/drop with >100 dice exceeds the limit
    let err = distribution("200d6kh1").unwrap_err();
    assert!(matches!(err, EngineError::TooComplex));
}

#[test]
fn distribution_too_complex_for_large_ndx_convolution() {
    // 1000d1000 PMF output size 999,001 > MAX_PMF_SIZE
    let err = distribution("1000d1000").unwrap_err();
    assert!(matches!(err, EngineError::TooComplex));
}

#[test]
fn distribution_too_complex_for_multiply_large_pmf_output() {
    // 10000 * (1000d6): factor 10000 passes the literal-factor check (not > 10_000)
    // but the result PMF would need (5001-1)*10000+1 = 50,000,001 entries
    let err = distribution("10000*(1000d6)").unwrap_err();
    assert!(matches!(err, EngineError::TooComplex));
}

#[test]
fn distribution_too_complex_for_large_literal_multiplier() {
    // A literal factor larger than 10_000 is rejected to prevent OOM
    let expr = parse("99999*d6").unwrap();
    let err = ttrpg_dice_engine::compute_distribution(&expr, "99999*d6").unwrap_err();
    assert!(matches!(err, EngineError::TooComplex));
}

// ---- Convolution primitives ----

#[test]
fn convolution_sum_of_two_uniform() {
    let a: Pmf = (1, vec![1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0]); // d3
    let b: Pmf = (1, vec![1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0]); // d3
    let result = convolve(&a, &b);
    assert_eq!(result.0, 2); // min = 2
    assert_eq!(result.1.len(), 5); // 2..=6
    let sum: f64 = result.1.iter().sum();
    assert!((sum - 1.0).abs() < 1e-10, "PMF sum after convolve = {sum}");
}

#[test]
fn pmf_mean_d6() {
    let pmf = single_die_pmf(6);
    let mean = pmf_mean(&pmf);
    assert!((mean - 3.5).abs() < 1e-10);
}

#[test]
fn pmf_percentile_d6_median() {
    let pmf = single_die_pmf(6);
    let median = pmf_percentile(&pmf, 0.5);
    assert!(median == 3 || median == 4); // CDF crosses 0.5 between 3 and 4 for d6
}
