use std::path::PathBuf;

use clap::Parser;
use dummy_data::model::OutputColumn;
use dummy_data::review::{sample_rows, validate_csv};
use dummy_data::{DEFAULT_OUTPUT_FILE_NAME, Error, GenerateConfig, Result, generate_dataset};

#[derive(Parser, Debug)]
#[command(
    name = "review_generated_output",
    about = "Generate a numbered batch of CSVs and validate their output conventions."
)]
struct ReviewCli {
    #[arg(short = 'n', long = "count", default_value_t = 3)]
    count: usize,

    #[arg(short = 'r', long = "rows", default_value_t = 100)]
    rows: usize,

    #[arg(short = 'o', long = "output-dir", default_value = "generated_samples/review_batch")]
    output_dir: PathBuf,

    #[arg(short = 's', long = "sample-rows", default_value_t = 2)]
    sample_rows: usize,
}

fn main() -> Result<()> {
    let cli = ReviewCli::parse();
    std::fs::create_dir_all(&cli.output_dir)?;

    let mut total_issues = Vec::new();

    for index in 1..=cli.count {
        let output_path = cli.output_dir.join(format!("sample_{index}.csv"));
        let config = GenerateConfig::new(cli.rows, OutputColumn::ALL.to_vec(), output_path.clone());
        generate_dataset(&config)?;
        println!("Generated {}", output_path.display());

        let samples = sample_rows(
            &output_path,
            cli.sample_rows,
            &["name", "email", "age", "status", "currency", "price", "total"],
        )?;
        println!("Sample rows from sample_{index}.csv:");
        for sample in samples {
            println!("  {sample:?}");
        }

        let issues = validate_csv(&output_path)?;
        if issues.is_empty() {
            println!("  Validation passed for sample_{index}.csv");
        } else {
            println!("  Validation issues for sample_{index}.csv:");
            for issue in &issues {
                println!("    - {issue}");
            }
            total_issues.extend(issues.into_iter().map(|issue| (output_path.clone(), issue)));
        }
    }

    if total_issues.is_empty() {
        println!(
            "Generated and validated {} file(s) with default output name `{}`.",
            cli.count, DEFAULT_OUTPUT_FILE_NAME
        );
        Ok(())
    } else {
        Err(Error::Generic(format!(
            "found {} validation issue(s) across the generated batch",
            total_issues.len()
        )))
    }
}
