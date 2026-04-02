mod cli;
use dummy_data::{GenerateConfig, Result, generate_dataset};

use crate::cli::Cli;

fn main() -> Result<()> {
    let cli = Cli::new();
    let output_path = cli.output_path()?;
    let config = GenerateConfig::new(cli.rows, cli.selected_columns(), output_path.clone());
    generate_dataset(&config)?;
    println!("Generated {} lines of dummy data at {}", &cli.rows, output_path.display());

    Ok(())
}
