use omniuil_core::benchmark::runner::run_benchmark;

#[test]
fn benchmark_runner_executes_real_engine_on_authoritative_dataset() {
    let report = run_benchmark().expect("benchmark must execute successfully");

    assert_eq!(report.total_samples, 16);
    assert_eq!(report.true_positive, 8, "vulnerable sample missed");
    assert_eq!(report.true_negative, 8, "safe sample incorrectly flagged");
    assert_eq!(report.false_positive, 0, "false-positive regression");
    assert_eq!(report.false_negative, 0, "false-negative regression");

    assert_eq!(
        report.true_positive + report.true_negative + report.false_positive + report.false_negative,
        report.total_samples,
        "confusion matrix must account for every sample"
    );

    for (metric_name, metric_value) in [
        ("precision", report.precision),
        ("recall", report.recall),
        ("F1-score", report.f1_score),
        ("accuracy", report.accuracy),
        ("specificity", report.specificity),
        ("balanced accuracy", report.balanced_accuracy),
        ("false-positive rate", report.fp_rate),
    ] {
        assert!(
            (0.0..=1.0).contains(&metric_value),
            "{} out of range: {}",
            metric_name,
            metric_value
        );
    }

    assert_eq!(report.precision, 1.0);
    assert_eq!(report.recall, 1.0);
    assert_eq!(report.f1_score, 1.0);
    assert_eq!(report.accuracy, 1.0);
    assert_eq!(report.specificity, 1.0);
    assert_eq!(report.balanced_accuracy, 1.0);
    assert_eq!(report.fp_rate, 0.0);

    assert_eq!(report.categories.len(), 7);

    let category_total: usize = report
        .categories
        .values()
        .map(|category| category.total_samples)
        .sum();

    let category_true_positives: usize = report
        .categories
        .values()
        .map(|category| category.true_positive)
        .sum();

    let category_false_positives: usize = report
        .categories
        .values()
        .map(|category| category.false_positive)
        .sum();

    let category_true_negatives: usize = report
        .categories
        .values()
        .map(|category| category.true_negative)
        .sum();

    let category_false_negatives: usize = report
        .categories
        .values()
        .map(|category| category.false_negative)
        .sum();

    assert_eq!(category_total, report.total_samples);
    assert_eq!(category_true_positives, report.true_positive);
    assert_eq!(category_false_positives, report.false_positive);
    assert_eq!(category_true_negatives, report.true_negative);
    assert_eq!(category_false_negatives, report.false_negative);

    let command_category = report
        .categories
        .get("command_injection")
        .expect("command_injection category must exist");

    assert_eq!(command_category.total_samples, 3);
    assert_eq!(command_category.true_positive, 2);
    assert_eq!(command_category.true_negative, 1);
    assert_eq!(command_category.false_positive, 0);
    assert_eq!(command_category.false_negative, 0);
    assert_eq!(command_category.metrics.f1_score, Some(1.0));

    let benign_category = report
        .categories
        .get("benign_code")
        .expect("benign_code category must exist");

    assert_eq!(benign_category.total_samples, 2);
    assert_eq!(benign_category.metrics.recall, None);
    assert_eq!(benign_category.metrics.specificity, Some(1.0));

    eprintln!(
        "REAL ENGINE BENCHMARK: total={} TP={} TN={} FP={} FN={} precision={:.4} recall={:.4} f1={:.4} accuracy={:.4} specificity={:.4} balanced_accuracy={:.4} fp_rate={:.4} latency_ms={} categories={}",
        report.total_samples,
        report.true_positive,
        report.true_negative,
        report.false_positive,
        report.false_negative,
        report.precision,
        report.recall,
        report.f1_score,
        report.accuracy,
        report.specificity,
        report.balanced_accuracy,
        report.fp_rate,
        report.latency_ms,
        report.categories.len(),
    );
}
