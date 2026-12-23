use super::*;

#[test]
fn duckdb__expr__predicate__is_true__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x IS TRUE",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
}

#[test]
fn duckdb__expr__predicate__is_false__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x IS FALSE",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordFalse "FALSE")))"#
  );
}

#[test]
fn duckdb__expr__predicate__is_not_true__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x IS NOT TRUE",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
}
