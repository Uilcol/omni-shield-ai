use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::io;

fn default_category() -> String {
    "uncategorized".to_string()
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct DatasetSample {
    #[serde(default)]
    pub id: String,
    pub code: String,
    pub vulnerable: bool,
    #[serde(default = "default_category")]
    pub category: String,
}

pub struct DatasetLoader;

impl DatasetLoader {
    /// Compatibility loader: returns only source-code strings.
    pub fn load_from_file(path: &str) -> Result<Vec<String>, io::Error> {
        let samples = Self::load_labeled_from_file(path)?;
        Ok(samples.into_iter().map(|sample| sample.code).collect())
    }

    /// Loads labeled samples and normalizes optional metadata.
    ///
    /// Older datasets containing only `code` and `vulnerable` remain valid.
    pub fn load_labeled_from_file(path: &str) -> Result<Vec<DatasetSample>, io::Error> {
        let content = fs::read_to_string(path)?;

        let mut samples: Vec<DatasetSample> = serde_json::from_str(&content).map_err(|error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Invalid benchmark dataset '{}': {}", path, error),
            )
        })?;

        let mut seen_ids = HashSet::with_capacity(samples.len());

        for (index, sample) in samples.iter_mut().enumerate() {
            sample.id = sample.id.trim().to_string();
            if sample.id.is_empty() {
                sample.id = format!("sample-{:04}", index + 1);
            }

            sample.category = sample.category.trim().to_string();
            if sample.category.is_empty() {
                sample.category = default_category();
            }

            if !seen_ids.insert(sample.id.clone()) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "Duplicate benchmark sample id '{}' in '{}'",
                        sample.id, path
                    ),
                ));
            }
        }

        Ok(samples)
    }
}
