use super::*;

#[test]
fn duckdb__expr__string__single_quoted__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "'hello'",
    r#"(StringLiteral
  (String "'hello'"))"#
  );
}

#[test]
fn duckdb__expr__string__escaped__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "'it''s'",
    r#"(StringLiteral
  (String "'it''s'"))"#
  );
}

#[test]
fn duckdb__expr__string__dollar_quoted__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "$$hello world$$",
    r#"(StringLiteral
  (HeredocString "$$hello world$$"))"#
  );
}
