pub mod catalog;
pub mod error;
pub mod generator;
#[macro_use]
pub mod macros;
pub mod model;
pub mod prelude;
pub mod random;
#[cfg(feature = "review-tools")]
pub mod review;
pub mod text;

use std::fs::File;
use std::path::PathBuf;

use csv::Writer;

pub use crate::error::{Error, Result};
use crate::generator::DatasetGenerator;
use crate::model::{DummyRow, OutputColumn};
use crate::random::RandomSource;
use crate::text::ProceduralTextGenerator;

pub const DEFAULT_OUTPUT_FILE_NAME: &str = "dummy_data.csv";
pub const DEFAULT_ROW_COUNT: usize = 1_000;
pub const PROGRESS_INTERVAL: usize = 100;

/// Keeps dataset generation callable from multiple binaries and tests without
/// duplicating the wiring between CLI, generator, and writer boundaries.
#[derive(Debug, Clone)]
pub struct GenerateConfig {
    pub rows:        usize,
    pub columns:     Vec<OutputColumn>,
    pub output_path: PathBuf,
}

impl GenerateConfig {
    #[must_use]
    pub fn new(rows: usize, columns: Vec<OutputColumn>, output_path: PathBuf) -> Self {
        Self {
            rows,
            columns,
            output_path,
        }
    }
}

/// Reuses one generation path across the CLI, review tooling, and tests so
/// output behavior stays consistent no matter how the crate is exercised.
///
/// # Errors
///
/// Returns an error when the output file cannot be created, when CSV records
/// cannot be written, or when the writer cannot be flushed.
pub fn generate_dataset(config: &GenerateConfig) -> Result<()> {
    let file = File::create(&config.output_path)?;
    let mut writer = Writer::from_writer(file);
    let row_random = RandomSource::new(rand::rng());
    let text_random = RandomSource::new(rand::rng());
    let text = ProceduralTextGenerator::new(text_random);
    let mut generator = DatasetGenerator::new(row_random, text);

    writer.write_record(DummyRow::header(&config.columns))?;

    for row_index in 0..config.rows {
        writer.write_record(generator.generate_row().into_record(&config.columns))?;
        report_progress(row_index + 1);
    }

    writer.flush()?;
    Ok(())
}

pub fn report_progress(row_count: usize) {
    if row_count.is_multiple_of(PROGRESS_INTERVAL) {
        eprintln!("Progress: {row_count} lines generated...");
    }
}
