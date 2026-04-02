# Documentation index

This directory is the lookup table for repo-specific documentation. Use the
table keywords to find the narrowest page that matches the task before reading
more than you need.

| Document | Use when | Description | Keywords |
| --- | --- | --- | --- |
| [project-overview.md](project-overview.md) | You need the repo's purpose, current state, or cleanup goals. | Summarizes what the crate does today, what is rough about the current implementation, and what the near-term direction is. | overview, purpose, current-state, cleanup, dummy-data, datasets, testing |
| [format-and-column-architecture.md](format-and-column-architecture.md) | You are changing how formats, schemas, columns, or row generation are modeled. | Describes the intended separation between file formats, column generators, schemas, and typed row values. | architecture, traits, csv, tsv, parquet, columns, schema, generators, row-model |
| [development-workflow.md](development-workflow.md) | You need repo-local commands, verification flow, or VCS expectations. | Documents the expected `jj` and `makers` workflow for this repository. | workflow, jj, makers, format, check, test, verification, docs |

When you add a new page under `docs/`, add it to this table in the same change
with a short description and keyword set.
