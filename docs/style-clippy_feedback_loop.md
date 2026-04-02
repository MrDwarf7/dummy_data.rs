# Clippy feedback loop

This page explains how the repository should learn from Clippy output instead
of fixing the same warning family over and over.

## Goal

When Clippy catches a concrete pattern, the fix should not stop at the code
change. The warning should also feed back into repo guidance so future work is
less likely to recreate it.

## Working rule

Use this loop whenever Clippy surfaces a specific warning pattern:

1. Fix the code issue.
2. Decide whether the warning reflects a reusable style lesson.
3. Record that lesson in the relevant style or workflow documentation.
4. Update [AGENTS.md](../AGENTS.md) as well when the lesson changes how agents
   should generally operate in this repository.

## Good candidates

These warning families are strong candidates for being written down:

- repeated API-shape issues such as missing `#[must_use]` on public helpers,
- recurring documentation expectations such as `# Errors` or `# Panics`
  sections,
- naming mistakes that push code toward non-idiomatic APIs,
- and serialization mismatches where output formatting hides a data contract.

## Why

Clippy is most useful when it improves the next change, not only the current
one. Writing the lesson down turns one fix into a repo-level convention.
