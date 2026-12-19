use super::*;

/// IS NULL expression
#[test]
fn postgres__is_null__is_null__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// IS NOT NULL expression
#[test]
fn postgres__is_null__is_not_null__should_parse() {
  assert_expression!(
    PostgresDialect,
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
