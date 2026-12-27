use serde::Serialize;

/// Legacy benchmark metrics retained for downstream API compatibility.
#[deprecated(note = "Use ConfusionMatrix and calculate_metrics for new benchmark code.")]
#[derive(Debug, Clone, Copy, Default)]
pub struct BenchmarkMetrics {
    pub total_samples: usize,
    pub detected_vulnerabilities: usize,
    pub false_positives: usize,
    pub execution_time_ms: u128,
}

/// Legacy precision calculation retained for downstream compatibility.
#[deprecated(note = "Use calculate_metrics with a ConfusionMatrix.")]
#[allow(deprecated)]
pub fn precision(metrics: &BenchmarkMetrics) -> f64 {
    if metrics.detected_vulnerabilities == 0 {
        return 0.0;
    }

    let true_positives = metrics
        .detected_vulnerabilities
        .saturating_sub(metrics.false_positives);

    true_positives as f64 / metrics.detected_vulnerabilities as f64
}

/// Preserves the historical calculation; this is not the conventional
/// false-positive rate because the legacy structure has no true-negative count.
#[deprecated(note = "Use calculate_metrics with a ConfusionMatrix.")]
#[allow(deprecated)]
pub fn false_positive_rate(metrics: &BenchmarkMetrics) -> f64 {
    if metrics.detected_vulnerabilities == 0 {
        return 0.0;
    }

    metrics.false_positives as f64 / metrics.detected_vulnerabilities as f64
}

/// Confusion-matrix counters for binary vulnerability classification.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct ConfusionMatrix {
    pub true_positive: usize,
    pub false_positive: usize,
    pub true_negative: usize,
    pub false_negative: usize,
}

impl ConfusionMatrix {
    pub fn total(&self) -> usize {
        self.true_positive + self.false_positive + self.true_negative + self.false_negative
    }
}

/// Metrics that are optional when their mathematical denominator is zero.
///
/// `None` means that the metric is undefined for the available samples.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ClassificationMetrics {
    pub precision: Option<f64>,
    pub recall: Option<f64>,
    pub f1_score: Option<f64>,
    pub accuracy: Option<f64>,
    pub specificity: Option<f64>,
    pub balanced_accuracy: Option<f64>,
    pub fp_rate: Option<f64>,
}

fn ratio(numerator: usize, denominator: usize) -> Option<f64> {
    if denominator == 0 {
        None
    } else {
        Some(numerator as f64 / denominator as f64)
    }
}

/// Calculates binary-classification metrics from a confusion matrix.
pub fn calculate_metrics(matrix: ConfusionMatrix) -> ClassificationMetrics {
    let tp = matrix.true_positive;
    let fp = matrix.false_positive;
    let tn = matrix.true_negative;
    let fn_count = matrix.false_negative;

    let precision = ratio(tp, tp + fp);
    let recall = ratio(tp, tp + fn_count);

    // F1 = 2TP / (2TP + FP + FN).
    // A zero score is valid when errors exist but there are no true positives.
    // None is reserved for a truly zero denominator.
    let f1_score = ratio(2 * tp, 2 * tp + fp + fn_count);

    let accuracy = ratio(tp + tn, matrix.total());
    let specificity = ratio(tn, tn + fp);
    let balanced_accuracy = match (recall, specificity) {
        (Some(sensitivity), Some(specificity)) => Some((sensitivity + specificity) / 2.0),
        _ => None,
    };
    let fp_rate = ratio(fp, tn + fp);

    ClassificationMetrics {
        precision,
        recall,
        f1_score,
        accuracy,
        specificity,
        balanced_accuracy,
        fp_rate,
    }
}

#[cfg(test)]
mod tests {
    use super::{calculate_metrics, ConfusionMatrix};

    #[test]
    fn perfect_classification_has_all_metrics_equal_to_one() {
        let matrix = ConfusionMatrix {
            true_positive: 8,
            false_positive: 0,
            true_negative: 8,
            false_negative: 0,
        };

        let metrics = calculate_metrics(matrix);

        assert_eq!(metrics.precision, Some(1.0));
        assert_eq!(metrics.recall, Some(1.0));
        assert_eq!(metrics.f1_score, Some(1.0));
        assert_eq!(metrics.accuracy, Some(1.0));
        assert_eq!(metrics.specificity, Some(1.0));
        assert_eq!(metrics.balanced_accuracy, Some(1.0));
        assert_eq!(metrics.fp_rate, Some(0.0));
    }

    #[test]
    fn undefined_metrics_are_none_when_denominators_are_zero() {
        let metrics = calculate_metrics(ConfusionMatrix::default());

        assert_eq!(metrics.precision, None);
        assert_eq!(metrics.recall, None);
        assert_eq!(metrics.f1_score, None);
        assert_eq!(metrics.accuracy, None);
        assert_eq!(metrics.specificity, None);
        assert_eq!(metrics.balanced_accuracy, None);
        assert_eq!(metrics.fp_rate, None);
    }

    #[test]
    fn f1_is_zero_when_errors_exist_without_true_positives() {
        let matrix = ConfusionMatrix {
            true_positive: 0,
            false_positive: 2,
            true_negative: 3,
            false_negative: 4,
        };

        let metrics = calculate_metrics(matrix);

        assert_eq!(metrics.precision, Some(0.0));
        assert_eq!(metrics.recall, Some(0.0));
        assert_eq!(metrics.f1_score, Some(0.0));
    }

    #[test]
    fn metrics_match_a_mixed_confusion_matrix() {
        let matrix = ConfusionMatrix {
            true_positive: 4,
            false_positive: 2,
            true_negative: 6,
            false_negative: 3,
        };

        let metrics = calculate_metrics(matrix);

        assert!((metrics.precision.unwrap() - (4.0 / 6.0)).abs() < 1e-12);
        assert!((metrics.recall.unwrap() - (4.0 / 7.0)).abs() < 1e-12);
        assert!((metrics.f1_score.unwrap() - (8.0 / 13.0)).abs() < 1e-12);
        assert!((metrics.accuracy.unwrap() - (10.0 / 15.0)).abs() < 1e-12);
        assert!((metrics.specificity.unwrap() - 0.75).abs() < 1e-12);
        assert!((metrics.balanced_accuracy.unwrap() - ((4.0 / 7.0 + 0.75) / 2.0)).abs() < 1e-12);
        assert!((metrics.fp_rate.unwrap() - 0.25).abs() < 1e-12);
    }
}
