# Project scope

This crate generates dummy data for other tools to consume during testing. The
target direction includes multiple output formats such as CSV, TSV, Parquet,
and other structured files that downstream tooling may need.

## Current state

The current implementation is moving away from a single giant binary and toward
smaller modules with clearer ownership. The immediate cleanup focus is to keep
data generation, row modeling, and file output from collapsing back into one
catch-all module.

- Random value generation should stay separate from row modeling.
- Output behavior should stay separate from generation behavior.
- New formats and new column types should have clear seams to plug into.

## Immediate goals

The cleanup work should make the crate easier to extend without turning it into
an over-engineered framework.

- Separate format-specific writing from row and column generation.
- Make it straightforward to add new column behaviors without editing a giant
  `match` block in one file.
- Preserve strong typing until the final serialization boundary.
- Keep generation reproducible when a caller supplies a seed.

## What to avoid

The next iteration should not keep growing `src/main.rs` as a catch-all module.
Prefer smaller modules with clear ownership over a single "manager" type that
knows about every format and every column at once.
