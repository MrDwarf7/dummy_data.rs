# Documentation index

This directory is the lookup table for repo-specific documentation. Use the
table keywords to find the narrowest page that matches the task before reading
more than you need. Agents should treat this file as the first place to look
when they need more context than `AGENTS.md` provides.

| Document | Use when | Description | Keywords |
| --- | --- | --- | --- |
| [overview-project_scope.md](overview-project_scope.md) | You need the repo's purpose, current state, or cleanup goals. | Summarizes what the crate does today, what is rough about the current implementation, and what the near-term direction is. | overview, purpose, current-state, cleanup, dummy-data, datasets, testing |
| [design-format_and_column_architecture.md](design-format_and_column_architecture.md) | You are changing how formats, schemas, columns, or row generation are modeled. | Describes the intended separation between file formats, column generators, schemas, and typed row values. | design, architecture, traits, csv, tsv, parquet, columns, schema, generators, row-model |
| [feature-cli_configuration.md](feature-cli_configuration.md) | You are changing how the binary is configured or how callers choose output columns, row counts, or destination paths. | Explains the CLI shape, why runtime configuration matters, and how column selection is exposed without hard-coding output behavior. | feature, cli, clap, columns, rows, output, csv, arguments, runtime, configuration |
| [feature-procedural_text_generation.md](feature-procedural_text_generation.md) | You are working on replacing hard-coded text catalogs with runtime generation. | Explains why large fixed string tables are being removed and records the trait-backed procedural text-generation approach. | feature, text, procedural, generation, names, lorem, catalogs, ascii, runtime, trait |
| [style-clippy_feedback_loop.md](style-clippy_feedback_loop.md) | You are deciding whether a lint fix should become a durable repo rule. | Describes how Clippy findings should feed back into repo style guidance and agent behavior. | style, clippy, lint, warnings, feedback-loop, must_use, errors-doc, panics-doc, conventions |
| [workflow-development.md](workflow-development.md) | You need repo-local commands, verification flow, or VCS expectations. | Documents the expected `jj` and `makers` workflow for this repository, including the full-sweep `cargo make A` command. | workflow, jj, makers, cargo-make, cargo make A, format, check, test, verification |
| [style-document_naming.md](style-document_naming.md) | You are adding or renaming documentation files. | Defines the required prefixed naming convention for docs and the rule to keep the index updated. | style, docs, naming, prefixes, feature, design, overview, workflow, lookup-table |

When you add a new page under `docs/`, add it to this table in the same change
with a short description and keyword set.
