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
2. Read [docs/index.md](docs/index.md), which is the lookup table for any
   deeper repo-specific context you need.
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

- `cargo make A` or `makers A` is the default full-sweep verification command.
  It is the go-to command after work is complete.
- `makers f` for Rust and TOML formatting.
- `makers c` for `cargo check`.
- `makers t` for the normal test suite.
- `makers ta` for the broader `test_all` path.
- `makers docs` for Rust API docs when documentation changes need a doc build.

For code changes, prefer `cargo make A` unless you are doing a narrower loop
while iterating. If a task is docs-only, say that code tests were not needed.

- Do not redundantly run `cargo check` or `cargo test` again after `makers A`
  as a final verification step unless you are debugging a specific failure.
  `makers A` already covers formatting, `cargo check`, Clippy, builds, and the
  repository's test flow.
- Use `makers c`, `makers t`, or `makers ta` only for narrower loops while
  iterating or when you specifically need that smaller slice.
- If you are unsure what a `makers` target includes, grep
  [Makefile.toml](Makefile.toml) and the files under [build/](build/) for the
  relevant task name instead of assuming.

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

The `docs/` directory is the discovery entry point for repo-specific guidance,
and [docs/index.md](docs/index.md) is the lookup table agents should use when
they need to understand the repository further.

- Add new documentation pages to [docs/index.md](docs/index.md).
- Include concise descriptions and search keywords in the index table.
- Name documentation files with a prefix that explains intent, followed by the
  subject they describe. Examples: `feature-csv_support.md`,
  `style-struct_shapes.md`, `workflow-development.md`.
- Keep docs grounded in the current codebase and clearly label planned design as
  planned design.
- If behavior changes, update the relevant docs in the same change when
  practical.
- Any guardrails, scaffolding conventions, or changes to agent operating
  structure discovered during work should be added to this `AGENTS.md`
  automatically without waiting for a separate user request.
- When Clippy surfaces a concrete warning pattern and you fix it, record the
  lesson in the relevant style documentation or add a new style page if needed.
  The goal is to stop paying the same lint tax repeatedly.
- Documentation comments must explain why code is structured a certain way, not
  restate what the code already makes obvious.
- Primary constructs, especially traits and the types that anchor them, must be
  documented when introduced and their documentation must be updated when major
  behavioral or structural changes are made.

## Editing guidance

Before editing, read the file you are about to change.

- Extend existing helpers when they already model the right ownership.
- Avoid broad rewrites unless the task explicitly calls for them.
- Leave comments only when they explain non-obvious intent.
- Prefer dependency injection over internal default construction so behavior is
  easier to swap, test, and extend.
- Keep functions focused on one job.
- Add or update tests with code changes, and delegate test writing and test
  execution to sub-agents when the task includes implementation work.
