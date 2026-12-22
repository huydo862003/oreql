use super::*;

/// DuckDB `$name` or `$1` prepared statement parameter placeholder
#[test]
fn duckdb__expressions__placeholder__named__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "$param",
    r#"(PlaceholderExpression
  (Variable "$param"))"#
  );
}
