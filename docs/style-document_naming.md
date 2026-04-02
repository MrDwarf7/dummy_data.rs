# Document naming

The `docs/` directory should use filenames that tell an agent what kind of
document it is before the file is opened.

## Naming pattern

Use this pattern:

`<prefix>-<subject>.md`

Examples:

- `feature-csv_support.md`
- `style-struct_shapes.md`
- `design-format_and_column_architecture.md`
- `workflow-development.md`

## Prefix guidance

Use short prefixes that explain intent:

- `overview-` for project or subsystem summaries.
- `workflow-` for commands, process, and contribution flow.
- `style-` for conventions and rules.
- `design-` for architecture and planned structure.
- `feature-` for user-facing or implementation-facing feature docs.

## Index requirement

Every new documentation file must be added to [index.md](index.md) with:

- a link,
- a concise description, and
- keywords that make it searchable without loading the whole docs tree.
