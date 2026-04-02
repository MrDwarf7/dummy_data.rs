# Agent Instructions

These instructions refine the global agent rules for
`/home/dwarf/Documents/GitHub_Projects/Rust/dummy_data`.

## Project purpose

This crate exists to generate dummy datasets for downstream tooling that
consumes CSV, TSV, Parquet, and related file formats.

The current codebase is an early scaffold. Treat `src/main.rs` as a temporary
starting point, not a design to extend indefinitely.

## First reads

Before making changes, load context in this order:

1. Read this `AGENTS.md`.
2. Read [docs/index.md](docs/index.md).
3. Open only the specific docs that match the task keywords.
4. Read the relevant Rust modules before editing them.

Do not bulk-load the whole repository when a narrow slice is enough.

## Version control

This repository uses `jj`.

- Use `jj status` to inspect state.
- Do not use `git` commands inside this repository.
- Keep changes small and describe them with Conventional Commit style messages.
- If the repository starts with an uncommitted scaffold, separate setup work
  from your own focused change when practical.

## Task tracking

This repository does not currently appear to have beads configured.

- If beads is added later, treat it as the task source of truth.
- Until then, keep handoff notes explicit in the final response.

## Build and verification

Use the project tooling that already exists:

- `makers f` for Rust and TOML formatting.
- `makers c` for `cargo check`.
- `makers t` for tests.
- `makers docs` for Rust API docs when documentation changes need a doc build.

For code changes, prefer the sequence `makers f`, `makers c`, and `makers t`.
If a task is docs-only, say that code tests were not needed.

## Rust design expectations

Keep the implementation idiomatic and strongly typed.

- Prefer small modules over growing `src/main.rs`.
- Prefer structs and enums for data ownership and finite state.
- Use traits for open extension points, not as a substitute for every enum.
- Fail fast with clear errors instead of silently coercing bad input.
- Keep parsing, generation, and file writing as separate responsibilities.
- Prefer deterministic generation paths when possible, especially through
  explicit seeds and reproducible configuration.
- Avoid stringly typed intermediate data when a typed value model can preserve
  invariants.

## Format and column architecture

The near-term design goal is to separate file-format behavior from
column-generation behavior.

- Put CSV, TSV, Parquet, and future output formats behind a shared format trait
  or equivalent abstraction.
- Treat CSV and TSV as one delimited-text family with a configurable delimiter,
  not two copy-pasted implementations.
- Keep Parquet-specific encoding concerns behind the same outer abstraction, but
  do not force it through a text-oriented API.
- Put reusable column behaviors behind a column trait or trait-backed strategy.
- Keep schema definition separate from row generation and file emission.
- Prefer a typed row value representation that writers encode at the boundary.

When the set of built-in column kinds is closed and unlikely to vary per user,
an enum plus trait implementations is usually more idiomatic than a large
trait-object graph. When the goal is user-extensible generators, traits are the
right default.

## Documentation rules

The `docs/` directory is the discovery entry point for repo-specific guidance.

- Add new documentation pages to [docs/index.md](docs/index.md).
- Include concise descriptions and search keywords in the index table.
- Keep docs grounded in the current codebase and clearly label planned design as
  planned design.
- If behavior changes, update the relevant docs in the same change when
  practical.

## Editing guidance

Before editing, read the file you are about to change.

- Extend existing helpers when they already model the right ownership.
- Avoid broad rewrites unless the task explicitly calls for them.
- Leave comments only when they explain non-obvious intent.
- Keep functions focused on one job.
- Add or update tests with code changes, and delegate test writing and test
  execution to sub-agents when the task includes implementation work.
