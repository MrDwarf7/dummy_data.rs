# Format and column architecture

The main cleanup goal is to make file formats and column behaviors extensible
without spreading format-specific conditionals through the whole crate. This
page describes the intended direction, not a locked API.

## Design split

Model the crate around four distinct concerns:

1. Schema definition.
2. Column value generation.
3. Row assembly.
4. File-format writing.

Keeping these boundaries explicit makes it much easier to add TSV or Parquet
support without rewriting the generators.

## Recommended abstractions

Use traits for open extension points and concrete types for owned data.

```rust
pub trait ColumnGenerator {
    fn header(&self) -> &str;
    fn logical_type(&self) -> ColumnType;
    fn generate(&self, row_index: usize, rng: &mut dyn rand::RngCore) -> Value;
}

pub trait FileFormat {
    fn name(&self) -> &'static str;
    fn extension(&self) -> &'static str;
    fn write_dataset(
        &self,
        schema: &Schema,
        rows: &[Row],
        output_path: &std::path::Path,
    ) -> crate::Result<()>;
}
```

The exact signatures can change, but the ownership boundaries matter more than
the names.

## Format guidance

CSV and TSV are both delimited-text outputs. Keep them behind one shared
implementation with the delimiter supplied as configuration.

Parquet is a different class of output. Keep it behind the same outer format
abstraction, but let it use a binary-friendly implementation rather than
forcing it through text-writer assumptions.

## Column guidance

Columns are a good trait boundary when you expect the set of generators to grow
over time. Typical examples include names, dates, UUIDs, money, colors, and
free-form text.

For finite built-in logical types, prefer a typed enum for the produced value.

```rust
pub enum Value {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Date(String),
}
```

That keeps the row model typed until the chosen writer encodes it.

## Practical heuristics

- Keep `Schema` as an ordered collection of columns.
- Let each column own its own generation rules and configuration.
- Keep row assembly generic over the column list.
- Keep writers responsible for headers, delimiters, escaping, and file layout.
- Avoid making generators return fully formatted CSV fragments.

If the crate later supports user-defined generators loaded from config, this
trait split still holds up. If the built-in set stays small and closed, an enum
can sit behind the same public behavior with less dynamic dispatch.
