// in-crate Error type
use std::path::{Path, PathBuf};

pub use crate::error::{Error, Result};

// #[allow(unused_imports)]
// pub use tracing::{debug, error, info, warn, trace};

// Wrapper struct
#[allow(dead_code)]
pub struct W<T>(pub T);

#[allow(dead_code)]
pub fn time<T>(t: &str, f: impl FnOnce() -> T) -> T {
    eprintln!("{t}: Starting");
    let start = std::time::Instant::now();
    let r = f();
    let elapsed = start.elapsed();
    eprintln!("{t}: Elapsed: {elapsed:?}");
    r
}

#[allow(dead_code)]
#[cfg(not(debug_assertions))]
fn current_path() -> Result<std::path::PathBuf> {
    std::env::current_exe()
        .map_err(|e| e.to_string())
        .map_err(Error::Generic)
}

#[allow(dead_code)]
#[cfg(debug_assertions)]
fn current_path() -> Result<std::path::PathBuf> {
    std::env::current_dir()
        .map_err(|e| e.to_string())
        .map_err(Error::Generic)
}

fn current_base_dir() -> Result<PathBuf> {
    let base_path = current_path()?;

    if base_path.is_dir() {
        Ok(base_path)
    } else {
        base_path
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| Error::Generic("current path has no parent directory".to_string()))
    }
}

fn ends_with_path_separator(path: &str) -> bool {
    path.ends_with(std::path::MAIN_SEPARATOR) || path.ends_with('/') || path.ends_with('\\')
}

fn resolve_output_path_from(base_dir: &Path, raw_path: &str, default_file_name: &str) -> Result<PathBuf> {
    let requested_path = Path::new(raw_path);
    let resolved_path = if requested_path.is_absolute() {
        requested_path.to_path_buf()
    } else {
        base_dir.join(requested_path)
    };

    let target_path = if ends_with_path_separator(raw_path) || resolved_path.is_dir() {
        resolved_path.join(default_file_name)
    } else {
        resolved_path
    };

    let parent_dir = target_path
        .parent()
        .ok_or_else(|| Error::Generic("output path has no parent directory".to_string()))?;

    if parent_dir.exists() {
        if !parent_dir.is_dir() {
            return Err(Error::Generic(format!(
                "output parent exists but is not a directory: {}",
                parent_dir.display()
            )));
        }
    } else {
        std::fs::create_dir_all(parent_dir)?;
    }

    Ok(target_path)
}

/// Resolves user-provided output input into a writable file path while keeping
/// debug and release builds aligned with the crate's existing base-path rules.
///
/// # Errors
///
/// Returns an error when the runtime base directory cannot be determined, when
/// the final path has no parent directory, or when parent directory creation
/// fails.
pub fn resolve_output_path(raw_path: &str, default_file_name: &str) -> Result<PathBuf> {
    let base_dir = current_base_dir()?;
    resolve_output_path_from(&base_dir, raw_path, default_file_name)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::resolve_output_path_from;

    #[test]
    fn relative_file_paths_resolve_under_base_dir() {
        let base_dir = TempDir::new().expect("base dir should be creatable");

        let output = resolve_output_path_from(base_dir.path(), "my_folder/file.csv", "dummy_data.csv")
            .expect("relative file path should resolve");

        assert_eq!(output, base_dir.path().join("my_folder/file.csv"));
        assert!(base_dir.path().join("my_folder").is_dir());
    }

    #[test]
    fn relative_directory_paths_append_default_name() {
        let base_dir = TempDir::new().expect("base dir should be creatable");

        let output = resolve_output_path_from(base_dir.path(), "my_folder/", "dummy_data.csv")
            .expect("directory path should resolve");

        assert_eq!(output, base_dir.path().join("my_folder/dummy_data.csv"));
        assert!(base_dir.path().join("my_folder").is_dir());
    }

    #[test]
    fn absolute_paths_are_used_as_given() {
        let base_dir = TempDir::new().expect("base dir should be creatable");
        let absolute_dir = TempDir::new().expect("absolute target dir should be creatable");

        let output = resolve_output_path_from(
            base_dir.path(),
            &absolute_dir.path().join("nested/file.csv").to_string_lossy(),
            "dummy_data.csv",
        )
        .expect("absolute path should resolve");

        assert_eq!(output, absolute_dir.path().join("nested/file.csv"));
        assert!(absolute_dir.path().join("nested").is_dir());
    }

    #[test]
    fn existing_directories_append_default_name_even_without_trailing_separator() {
        let base_dir = TempDir::new().expect("base dir should be creatable");
        let existing_dir = base_dir.path().join("already_here");
        fs::create_dir_all(&existing_dir).expect("existing dir should be creatable");

        let output = resolve_output_path_from(base_dir.path(), &existing_dir.to_string_lossy(), "dummy_data.csv")
            .expect("existing directory should resolve");

        assert_eq!(output, existing_dir.join("dummy_data.csv"));
    }
}

// #[derive(Clone)]
// pub struct LevelWrapper<L, E>
// where
//     L: Into<tracing::Level>,
//     E: Into<tracing_subscriber::filter::EnvFilter>,
// {
//     pub level:      L,
//     pub env_filter: E,
// }

// pub type TracingSubscriber = tracing_subscriber::fmt::SubscriberBuilder<
//     tracing_subscriber::fmt::format::DefaultFields,
//     tracing_subscriber::fmt::format::Format<tracing_subscriber::fmt::format::Full>,
//     // tracing_subscriber::EnvFilter,
// >;

// pub fn init_logger() -> TracingSubscriber {
//     tracing_subscriber::fmt()
//         .with_level(true)
//         .with_ansi(true)
//         .with_line_number(true)
//         .with_thread_ids(true)
//     // .with_env_filter(level)
//     // .with_span_events(tracing_subscriber::fmt::format::FmtSpan::CLOSE)
//     // .with_timer(tracing_subscriber::fmt::time::SystemTime)
// }
//
//

// More complex implementation that allows for custom levels and environment filters
// requires the use of the impl From<VerbosityLevel> for LevelWrapper<L, E> functionality in
// `cli.rs` file.

// pub fn init_logger<L, E>(level: LevelWrapper<L, E>) -> TracingSubscriber
// where
//     L: Into<tracing::Level> + Clone,
//     E: Into<tracing_subscriber::filter::EnvFilter>,
// {
//     let max_level: tracing::Level = level.level.clone().into();
//     let env_level: tracing_subscriber::filter::EnvFilter = level.env_filter.into();
//     tracing_subscriber::fmt()
//         .with_level(true)
//         .with_ansi(true)
//         .with_line_number(true)
//         .with_thread_ids(true)
//         .with_max_level(max_level)
//         .with_env_filter(env_level)
//     // .with_span_events(tracing_subscriber::fmt::format::FmtSpan::CLOSE)
//     // .with_timer(tracing_subscriber::fmt::time::SystemTime)
// }
