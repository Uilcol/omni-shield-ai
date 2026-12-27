use omniuil_core::benchmark::dataset_loader::DatasetLoader;
use std::collections::HashSet;

#[test]
fn authoritative_dataset_has_unique_ids_and_explicit_categories() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../benchmark/dataset/basic_dataset.json"
    );

    let samples =
        DatasetLoader::load_labeled_from_file(path).expect("dataset must load successfully");

    assert_eq!(samples.len(), 16);

    let mut ids = HashSet::new();
    let mut categories = HashSet::new();

    for sample in &samples {
        assert!(!sample.id.trim().is_empty(), "sample id must not be empty");
        assert!(
            ids.insert(sample.id.clone()),
            "duplicate sample id: {}",
            sample.id
        );

        assert!(
            !sample.category.trim().is_empty(),
            "sample category must not be empty: {}",
            sample.id
        );
        assert_ne!(
            sample.category, "uncategorized",
            "authoritative sample must have an explicit category: {}",
            sample.id
        );

        assert!(
            !sample.code.trim().is_empty(),
            "sample code must not be empty: {}",
            sample.id
        );

        categories.insert(sample.category.clone());
    }

    assert_eq!(ids.len(), 16);
    assert_eq!(categories.len(), 7);
}

fn temporary_dataset_path(label: &str) -> std::path::PathBuf {
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock must be valid")
        .as_nanos();

    std::env::temp_dir().join(format!(
        "omni-shield-{}-{}-{}.json",
        label,
        std::process::id(),
        timestamp
    ))
}

#[test]
fn legacy_dataset_without_metadata_remains_compatible() {
    let path = temporary_dataset_path("legacy");
    let content = r#"[
        {"code":"eval(user_input)","vulnerable":true},
        {"code":"print('safe')","vulnerable":false}
    ]"#;

    std::fs::write(&path, content).expect("legacy dataset must be written");
    let path_str = path.to_str().expect("temporary path must be valid UTF-8");

    let samples = DatasetLoader::load_labeled_from_file(path_str)
        .expect("legacy dataset must remain loadable");

    assert_eq!(samples.len(), 2);
    assert_eq!(samples[0].id, "sample-0001");
    assert_eq!(samples[1].id, "sample-0002");
    assert_eq!(samples[0].category, "uncategorized");
    assert_eq!(samples[1].category, "uncategorized");

    let codes = DatasetLoader::load_from_file(path_str)
        .expect("compatibility loader must return source-code strings");

    assert_eq!(codes.len(), 2);
    assert_eq!(codes[0], "eval(user_input)");
    assert_eq!(codes[1], "print('safe')");

    std::fs::remove_file(path).expect("temporary dataset must be removed");
}

#[test]
fn duplicate_explicit_sample_ids_are_rejected() {
    let path = temporary_dataset_path("duplicate");
    let content = r#"[
        {"id":"duplicate-id","category":"test","code":"eval(a)","vulnerable":true},
        {"id":"duplicate-id","category":"test","code":"print(a)","vulnerable":false}
    ]"#;

    std::fs::write(&path, content).expect("duplicate dataset must be written");
    let path_str = path.to_str().expect("temporary path must be valid UTF-8");

    let result = DatasetLoader::load_labeled_from_file(path_str);

    std::fs::remove_file(path).expect("temporary dataset must be removed");

    let error = result.expect_err("duplicate sample IDs must be rejected");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert!(error.to_string().contains("Duplicate benchmark sample id"));
}
