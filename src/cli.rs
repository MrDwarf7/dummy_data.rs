use std::collections::HashSet;

use clap::Parser;
use dummy_data::model::OutputColumn;
use dummy_data::prelude::{Result, resolve_output_path};
use dummy_data::{DEFAULT_OUTPUT_FILE_NAME, DEFAULT_ROW_COUNT};

fn parse_row_count(value: &str) -> std::result::Result<usize, String> {
    let count = value
        .parse::<usize>()
        .map_err(|_| format!("`{value}` is not a valid row count"))?;

    if count == 0 {
        Err("row count must be greater than zero".to_string())
    } else {
        Ok(count)
    }
}

#[rustfmt::skip]
#[derive(Parser, Debug)]
#[command(
    name = dummy_data::crate_name!(),
    author = dummy_data::crate_authors!(", "),
    version = dummy_data::crate_version!(),
    about = dummy_data::crate_description!(),
    long_about = "Generate configurable dummy CSV datasets for downstream fixture and file-format testing.",
    // Allows for the custom parsing of the version flag
    disable_version_flag = true,
    styles = get_styles()
)]
pub struct Cli {
    /// Columns to include in the generated CSV, in output order.
    #[arg(
        short = 'c',
        long = "columns",
        value_name = "COLUMN",
        value_delimiter = ',',
        num_args = 1..,
        help = "Columns to include. Accepts comma-separated values or repeated flags. Use -L to list the available column names.",
        long_help = "Columns to include in the generated CSV, in output order. Accepts comma-separated values or repeated flags. When omitted, the default full column set is used. Use --list-columns to print the supported names."
    )]
    pub columns: Vec<OutputColumn>,

    /// Number of rows to generate.
    #[arg(
        short = 'r',
        long = "rows",
        default_value_t = DEFAULT_ROW_COUNT,
        value_parser = parse_row_count,
        help = "Number of rows to generate.",
        long_help = "Number of rows to generate. The value must be greater than zero. When omitted, the generator uses the current default row count."
    )]
    pub rows: usize,

    /// Output CSV file path.
    #[arg(
        short = 'o',
        long = "output",
        default_value = DEFAULT_OUTPUT_FILE_NAME,
        value_hint = clap::ValueHint::FilePath,
        help = "Output CSV path.",
        long_help = "Output CSV path. Relative paths are resolved with the existing current-path helper so debug and release builds keep the repo's expected path behavior. If the value names a directory, or ends with a path separator, the default output file name is appended automatically. Missing parent directories are created before writing."
    )]
    pub output: String,

    /// Print the supported column names and exit.
    #[arg(
        short = 'L',
        long = "list-columns",
        help = "Print the supported column names and exit.",
        long_help = "Print the supported column names and exit without generating a dataset. Use this when you want to build a --columns selection without guessing the accepted names."
    )]
    pub list_columns: bool,

    /// Other version flag
    #[arg(short = 'v', short_alias = 'V', long = "version", help = "Prints version information")]
    pub version: bool,
}

impl Cli {
    pub fn new() -> Self {
        let cli = Self::parse();
        if cli.version {
            println!("{} {}", dummy_data::crate_name!(), dummy_data::crate_version!());
            std::process::exit(0);
        }
        if cli.list_columns {
            print_available_columns();
            std::process::exit(0);
        }
        cli
    }

    pub fn selected_columns(&self) -> Vec<OutputColumn> {
        let mut columns = if self.columns.is_empty() {
            OutputColumn::ALL.to_vec()
        } else {
            self.columns.clone()
        };

        let mut seen = HashSet::new();
        columns.drain(..).filter(|column| seen.insert(*column)).collect()
    }

    pub fn output_path(&self) -> Result<std::path::PathBuf> {
        resolve_output_path(&self.output, DEFAULT_OUTPUT_FILE_NAME)
    }
}

fn print_available_columns() {
    println!("Available columns:");

    for column in OutputColumn::ALL {
        println!("  {}", column.header());
    }
}

pub fn get_styles() -> clap::builder::Styles {
    clap::builder::Styles::styled()
        .usage(
            anstyle::Style::new()
                .bold()
                .underline()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::Yellow))), // When a command is inc. This is the tag collor for 'Usage:'
        )
        .header(
            anstyle::Style::new()
                .bold()
                .underline()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::Blue))), // Main headers in the help menu (e.g. Arguments, Options)
        )
        .literal(
            anstyle::Style::new().fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::BrightWhite))), // Strings for args etc { -t, --total }
        )
        .invalid(
            anstyle::Style::new()
                .bold()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::Red))),
        )
        .error(
            anstyle::Style::new()
                .bold()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::Red)))
                .effects(anstyle::Effects::ITALIC),
        )
        .valid(
            anstyle::Style::new()
                .bold()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::Cyan))),
        )
        .placeholder(anstyle::Style::new().fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::White))))
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use dummy_data::model::OutputColumn;

    use super::Cli;

    #[test]
    fn defaults_to_full_column_set() {
        let cli = Cli::try_parse_from(["dummy_data"]).expect("CLI should parse with defaults");

        assert_eq!(cli.rows, crate::cli::DEFAULT_ROW_COUNT);
        assert_eq!(cli.selected_columns(), OutputColumn::ALL.to_vec());
    }

    #[test]
    fn parses_custom_columns_and_preserves_order() {
        let cli = Cli::try_parse_from([
            "dummy_data",
            "--columns",
            "email,name,total,email",
            "--rows",
            "25",
            "--output",
            "fixtures/out.csv",
        ])
        .expect("CLI should parse custom column selections");

        assert_eq!(cli.rows, 25);
        assert_eq!(cli.selected_columns(), vec![OutputColumn::Email, OutputColumn::Name, OutputColumn::Total]);
        assert_eq!(cli.output, "fixtures/out.csv");
    }
}
