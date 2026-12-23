use super::*;

#[test]
fn duckdb__expr__typed_literal__date__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "DATE '2023-01-01'",
    r#"(DateLiteral
  (KeywordDate "DATE")
  (StringLiteral
    (Whitespace " ")
    (String "'2023-01-01'")))"#
  );
}

#[test]
fn duckdb__expr__typed_literal__timestamp__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "TIMESTAMP '2024-01-01 00:00:00'",
    r#"(TimestampLiteral
  (KeywordTimestamp "TIMESTAMP")
  (StringLiteral
    (Whitespace " ")
    (String "'2024-01-01 00:00:00'")))"#
  );
}
