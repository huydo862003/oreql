use super::*;

/* IS NULL */

/// IS NULL tests if expression is null
#[test]
fn mysql__is_null__with_is_null__should_parse() {
  assert_expression!(
    MysqlDialect,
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

/* IS NOT NULL */

/// IS NOT NULL uses IsExpression with NOT keyword
#[test]
fn mysql__is_null__with_is_not_null__should_parse() {
  assert_expression!(
    MysqlDialect,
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
fn mysql__expression__is_distinct_from__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a IS DISTINCT FROM b",
    r#"(IsExpression
  (Identifier "a")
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
