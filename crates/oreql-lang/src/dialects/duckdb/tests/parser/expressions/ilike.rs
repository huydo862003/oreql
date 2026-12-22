use super::*;

/// DuckDB ILIKE case-insensitive pattern matching
#[test]
fn duckdb__expr__ilike__basic__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "name ILIKE '%smith%'",
    r#"(IlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}

/// DuckDB NOT ILIKE negated case-insensitive pattern matching
#[test]
fn duckdb__expr__not_ilike__basic__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "name NOT ILIKE '%smith%'",
    r#"(IlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}
