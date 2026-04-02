# Development workflow

This repository uses `jj` for version control and `makers` for common Rust
tasks. Use these project tools instead of inventing one-off commands when an
existing task already covers the job.

## Version control

Use `jj`, not `git`, in this repository.

- Run `jj status` before starting work.
- Keep commit-message shaping lightweight while iterating.
- Focus on moving the codebase forward; commit splitting can happen later when
  needed.

## Common commands

These are the main commands to reach for during normal work:

- `cargo make A` or `makers A` runs the full repository verification sweep.
- `makers f` formats Rust and TOML files.
- `makers c` runs `cargo check`.
- `makers t` runs the test suite.
- `makers ta` runs the broader `test_all` path.
- `makers docs` builds Rust API documentation.

For completed code changes, `cargo make A` is the default final verification
command. Do not treat `cargo check` or `cargo test` as extra final-step work
after `makers A` unless you are chasing a specific failure, because `makers A`
already includes that coverage.

If you need to understand what a specific task expands to, inspect
[Makefile.toml](../Makefile.toml) and the task files under [build/](../build/)
instead of guessing.

## Documentation workflow

When you add or update docs, keep the documentation entry points current.

- Start from [index.md](index.md) to find the smallest relevant page.
- Add new docs pages to the index in the same change.
- Name docs with a prefix that explains intent, such as `feature-`,
  `style-`, `design-`, `overview-`, or `workflow-`.
- Keep design proposals clearly labeled as proposals until they land in code.
- When a Clippy warning exposes a repeatable style mistake, write the rule down
  in the relevant style documentation so the fix becomes a learned convention.

## Refactor workflow

When working on the format and column cleanup, prefer thin vertical steps over
one large rewrite.

- Extract one boundary at a time.
- Preserve behavior before broadening format support.
- Add tests as new seams appear.
- Avoid mixing architecture changes with unrelated cleanup.
