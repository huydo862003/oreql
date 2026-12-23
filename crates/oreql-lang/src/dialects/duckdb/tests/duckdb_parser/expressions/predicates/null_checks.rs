use super::*;

#[test]
fn duckdb__expr__predicate__is_null__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x IS NULL",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

#[test]
fn duckdb__expr__predicate__is_not_null__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x IS NOT NULL",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}
