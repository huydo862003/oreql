use super::*;

#[test]
fn oracle__is_null__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__is_null__not_null__should_parse() {
  assert_expression!(
    OracleDialect,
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

#[test]
fn oracle__expression__is_distinct_from__should_parse() {
  assert_expression!(
    OracleDialect,
    "a IS DISTINCT FROM b",
    r#"(IsExpression
  (KeywordA "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
