# CLI configuration

This feature gives the crate a stable external interface instead of forcing
every caller to accept the current hard-coded generation settings.

## Goal

You should be able to run the binary directly and control the three choices
that matter most during normal fixture generation:

- which columns are emitted,
- how many rows are written,
- and where the output file goes.

## Why

The generator is moving toward reusable format and column boundaries. Keeping
the executable hard-coded would work against that direction in a few ways:

- it would force every downstream workflow to patch code just to change simple
  runtime options,
- it would hide column selection outside the place where output shape is
  requested,
- and it would make future format-specific frontends harder to layer on top of
  the same generation core.

## Chosen approach

The CLI keeps the existing project template style, but only the parts that fit
this crate.

- `Cli::new()` remains the public entry point so version and other early-exit
  behaviors stay centralized.
- Compile-time crate metadata comes from the shared macros instead of getting
  duplicated in the parser definition.
- Column selection is modeled as a typed output-column enum, not as ad-hoc
  strings threaded through CSV writing.
- Relative output paths still resolve through the existing compile-time-aware
  path helper so debug and release builds behave consistently.
- Output path handling distinguishes file-like input from directory-like input
  so callers can target either a concrete file or a folder.

## Interface shape

The current interface supports:

- default generation with no arguments,
- `--rows` to control row count,
- `--output` to set the destination file,
- `--columns` for ordered column selection,
- and `--list-columns` to print the supported column names.

Column selection accepts comma-separated values and preserves the caller's
requested order after duplicates are removed.

For output paths, the CLI keeps a few convenience rules:

- `file.csv` writes to that file under the current base directory.
- `my_folder/file.csv` writes to that relative file path and creates the parent
  directory if needed.
- `my_folder/` is treated as a directory target and becomes
  `my_folder/dummy_data.csv`.
- An absolute path is used exactly as written.
