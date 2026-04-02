#![cfg(feature = "review-tools")]

use dummy_data::model::OutputColumn;
use dummy_data::review::validate_csv;
use dummy_data::{GenerateConfig, generate_dataset};
use tempfile::TempDir;

#[test]
fn generated_batch_passes_output_review() {
    let temp_dir = TempDir::new().expect("temp dir should be creatable");

    for index in 1..=3 {
        let output_path = temp_dir.path().join(format!("sample_{index}.csv"));
        let config = GenerateConfig::new(100, OutputColumn::ALL.to_vec(), output_path.clone());
        generate_dataset(&config).expect("dataset generation should succeed");

        let issues = validate_csv(&output_path).expect("review should parse generated csv");
        assert!(issues.is_empty(), "generated output should pass validation, found issues: {issues:?}");
    }
}
