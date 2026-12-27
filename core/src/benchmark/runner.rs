use crate::benchmark::dataset_loader::{DatasetLoader, DatasetSample};
use crate::benchmark::metrics::{calculate_metrics, ConfusionMatrix};
use crate::benchmark::report::{BenchmarkReport, CategoryBenchmarkReport};
use crate::runtime::executor::RuntimeExecutor;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn run_benchmark() -> Result<BenchmarkReport, io::Error> {
    let dataset_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../benchmark/dataset/basic_dataset.json"
    );

    let samples = DatasetLoader::load_labeled_from_file(dataset_path)?;

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| {
            io::Error::other(format!(
                "Unable to determine benchmark timestamp: {}",
                error
            ))
        })?
        .as_nanos();

    let benchmark_root = std::env::temp_dir().join(format!(
        "omnishield-benchmark-{}-{}",
        std::process::id(),
        timestamp
    ));

    fs::create_dir_all(&benchmark_root)?;

    let result = run_samples(&samples, &benchmark_root);
    let cleanup_result = fs::remove_dir_all(&benchmark_root);

    match (result, cleanup_result) {
        (Ok(report), Ok(())) => Ok(report),
        (Ok(report), Err(error)) => {
            eprintln!(
                "Warning: failed to remove benchmark directory '{}': {}",
                benchmark_root.display(),
                error
            );
            Ok(report)
        }
        (Err(error), Ok(())) => Err(error),
        (Err(error), Err(cleanup_error)) => Err(io::Error::other(format!(
            "{}; additionally failed to clean benchmark directory '{}': {}",
            error,
            benchmark_root.display(),
            cleanup_error
        ))),
    }
}

fn record_result(matrix: &mut ConfusionMatrix, expected: bool, detected: bool) {
    match (expected, detected) {
        (true, true) => matrix.true_positive += 1,
        (false, true) => matrix.false_positive += 1,
        (false, false) => matrix.true_negative += 1,
        (true, false) => matrix.false_negative += 1,
    }
}

fn run_samples(
    samples: &[DatasetSample],
    benchmark_root: &Path,
) -> Result<BenchmarkReport, io::Error> {
    let started = std::time::Instant::now();

    let mut overall = ConfusionMatrix::default();
    let mut category_matrices: BTreeMap<String, ConfusionMatrix> = BTreeMap::new();

    for (index, sample) in samples.iter().enumerate() {
        let sample_path = benchmark_root.join(format!("sample_{:04}.py", index + 1));

        fs::write(&sample_path, &sample.code)?;

        let sample_path = sample_path
            .to_str()
            .ok_or_else(|| io::Error::other("Invalid benchmark sample path"))?;

        let findings = RuntimeExecutor::execute(sample_path);
        let detected = !findings.is_empty();

        record_result(&mut overall, sample.vulnerable, detected);

        let category_matrix = category_matrices
            .entry(sample.category.clone())
            .or_default();

        record_result(category_matrix, sample.vulnerable, detected);
    }

    let latency_ms = started.elapsed().as_millis();
    let overall_metrics = calculate_metrics(overall);

    let categories = category_matrices
        .into_iter()
        .map(|(category, matrix)| {
            let metrics = calculate_metrics(matrix);
            let category_report = CategoryBenchmarkReport {
                total_samples: matrix.total(),
                true_positive: matrix.true_positive,
                false_positive: matrix.false_positive,
                true_negative: matrix.true_negative,
                false_negative: matrix.false_negative,
                metrics,
            };

            (category, category_report)
        })
        .collect();

    Ok(BenchmarkReport {
        total_samples: overall.total(),
        true_positive: overall.true_positive,
        false_positive: overall.false_positive,
        true_negative: overall.true_negative,
        false_negative: overall.false_negative,
        fp_rate: overall_metrics.fp_rate.unwrap_or(0.0),
        precision: overall_metrics.precision.unwrap_or(0.0),
        recall: overall_metrics.recall.unwrap_or(0.0),
        f1_score: overall_metrics.f1_score.unwrap_or(0.0),
        accuracy: overall_metrics.accuracy.unwrap_or(0.0),
        specificity: overall_metrics.specificity.unwrap_or(0.0),
        balanced_accuracy: overall_metrics.balanced_accuracy.unwrap_or(0.0),
        latency_ms,
        categories,
    })
}
