use super::*;

/// NULL literal
#[test]
fn postgres__null__null_literal__should_parse() {
  assert_expression!(
    PostgresDialect,
    "NULL",
    r#"(NullLiteral
  (KeywordNull "NULL"))"#
  );
}

#[test]
fn postgres__null__is_null_col__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name IS NULL",
    r#"(IsExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordIs "IS")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}
