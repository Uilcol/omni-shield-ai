use crate::benchmark::metrics::ClassificationMetrics;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize)]
pub struct CategoryBenchmarkReport {
    pub total_samples: usize,
    pub true_positive: usize,
    pub false_positive: usize,
    pub true_negative: usize,
    pub false_negative: usize,
    pub metrics: ClassificationMetrics,
}

#[derive(Debug, Clone, Serialize)]
pub struct BenchmarkReport {
    pub total_samples: usize,
    pub true_positive: usize,
    pub false_positive: usize,
    pub true_negative: usize,
    pub false_negative: usize,
    pub fp_rate: f64,
    pub precision: f64,
    pub recall: f64,
    pub f1_score: f64,
    pub accuracy: f64,
    pub specificity: f64,
    pub balanced_accuracy: f64,
    pub latency_ms: u128,
    pub categories: BTreeMap<String, CategoryBenchmarkReport>,
}
