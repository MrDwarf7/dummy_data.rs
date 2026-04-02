# Procedural text generation

This feature replaces the large hard-coded text catalogs previously used for
names, companies, locations, products, and sentence-like fields.

## Goal

The generator should not depend on giant baked-in string tables for most of its
human-readable text. Instead, it should synthesize realistic-enough dummy text
on the fly from smaller reusable building blocks.

## Why

Large static text lists create a few problems:

- they bloat the source with data instead of behavior,
- they make the generator harder to extend or tune,
- they push new formats and future column generators toward copy-paste reuse,
- and they do not express the actual intent, which is "generate plausible
  dummy text," not "pick from this giant fixed bucket forever."

## Chosen approach

Use a generic pattern-driven generator interface with a procedural text
implementation as the default backend.

- `ValueGenerator<TextPattern>` defines the text-generation contract.
- `ProceduralTextGenerator` synthesizes names, sentences, domains, companies,
  products, and tags from compact phonetic and template components.
- The dataset generator depends on the generic generator contract plus injected
  `TextPattern` values, not a fixed method-shaped text API.
- Choice-driven branching is now surfaced at the call site through a reusable
  helper, so the selected enum type stays visible where behavior is requested
  instead of being buried inside a dedicated helper.
- Future format-specific or test-specific text generators can implement the same
  contract without changing the row generator.
- Finite categories such as currencies, statuses, TLDs, and similar bounded
  sets should live as enums with string conversion, not loose string tables.

## RNG policy

Repeated "generate a number and match on it" control flow should sit behind a
dedicated random helper, not get open-coded throughout the generator.

- `RandomSource` owns the RNG behavior.
- Enum-based branch selection uses `Choice` instead of raw integer matches.
- Weighted selection is explicit where probabilities matter, such as optional
  trailing clusters in procedural words.

## Dependency decision

This feature intentionally does not add a new external crate for text
generation right now.

- The immediate need is modest and local.
- A small internal generator keeps behavior obvious and easy to tailor.
- The code stays easy to replace later if a stronger library-backed text engine
  becomes worthwhile.

## Completion criteria

This feature is complete when:

1. The large hard-coded text catalogs are removed.
2. Text-heavy fields are generated procedurally at runtime.
3. Procedural text generation sits behind a trait boundary.
4. The resulting generator remains ASCII-safe and test-covered.
5. The full repository verification sweep still passes with `cargo make A`.
