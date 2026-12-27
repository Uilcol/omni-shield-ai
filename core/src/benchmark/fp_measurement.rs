use crate::benchmark::metrics::{calculate_metrics, ConfusionMatrix};

#[derive(Debug, Clone, PartialEq)]
pub struct FPMeasurementReport {
    pub total_samples: usize,
    pub true_positives: usize,
    pub true_negatives: usize,
    pub false_positives: usize,
    pub false_negatives: usize,
    pub precision: f64,
    pub recall: f64,
    pub f1_score: f64,
    pub accuracy: f64,
    pub specificity: f64,
    pub balanced_accuracy: f64,
    pub fp_rate: f64,
}

pub trait BenchmarkSample {
    fn source_code(&self) -> &String;
    fn expected_vulnerable(&self) -> bool;
}

impl BenchmarkSample for String {
    fn source_code(&self) -> &String {
        self
    }

    fn expected_vulnerable(&self) -> bool {
        let code = self.as_str();

        code.contains("eval(")
            || code.contains("exec(")
            || code.contains("os.system")
            || code.contains("subprocess")
            || code.contains("SELECT ")
            || code.contains("INSERT ")
            || code.contains("UPDATE ")
            || code.contains("DELETE ")
            || code.contains("password")
            || code.contains("secret")
            || code.contains("MD5")
    }
}

impl BenchmarkSample for (String, bool) {
    fn source_code(&self) -> &String {
        &self.0
    }

    fn expected_vulnerable(&self) -> bool {
        self.1
    }
}

pub struct FPMeasurementEngine;

impl FPMeasurementEngine {
    pub fn evaluate<T, F>(samples: &[T], analyzer: F) -> FPMeasurementReport
    where
        T: BenchmarkSample,
        F: Fn(&String) -> bool,
    {
        let mut matrix = ConfusionMatrix::default();

        for sample in samples {
            let expected_vulnerable = sample.expected_vulnerable();
            let detected = analyzer(sample.source_code());

            match (expected_vulnerable, detected) {
                (true, true) => matrix.true_positive += 1,
                (false, true) => matrix.false_positive += 1,
                (false, false) => matrix.true_negative += 1,
                (true, false) => matrix.false_negative += 1,
            }
        }

        let metrics = calculate_metrics(matrix);

        FPMeasurementReport {
            total_samples: samples.len(),
            true_positives: matrix.true_positive,
            true_negatives: matrix.true_negative,
            false_positives: matrix.false_positive,
            false_negatives: matrix.false_negative,
            precision: metrics.precision.unwrap_or(0.0),
            recall: metrics.recall.unwrap_or(0.0),
            f1_score: metrics.f1_score.unwrap_or(0.0),
            accuracy: metrics.accuracy.unwrap_or(0.0),
            specificity: metrics.specificity.unwrap_or(0.0),
            balanced_accuracy: metrics.balanced_accuracy.unwrap_or(0.0),
            fp_rate: metrics.fp_rate.unwrap_or(0.0),
        }
    }
}
