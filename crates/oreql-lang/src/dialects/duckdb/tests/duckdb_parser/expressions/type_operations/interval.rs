use super::*;

#[test]
fn duckdb__expr__interval__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "INTERVAL '1' DAY",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1'"))
  (Whitespace " ")
  (Identifier "DAY"))"#
  );
}

#[test]
fn duckdb__expr__interval__numeric__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "INTERVAL 1 YEAR",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (Identifier "YEAR"))"#
  );
}
