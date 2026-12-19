use super::*;

/* postfix ISNULL */

/// Postfix ISNULL tests if expression is null
#[test]
fn sqlite__is_null__with_postfix_isnull__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x ISNULL",
    r#"(UnaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (KeywordIsnull "ISNULL")))"#
  );
}

/* postfix NOTNULL */

/// Postfix NOTNULL tests if expression is not null
#[test]
fn sqlite__is_null__with_postfix_notnull__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x NOTNULL",
    r#"(UnaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (KeywordNotnull "NOTNULL")))"#
  );
}

/* IS NOT NULL */

/// IS NOT NULL uses IsExpression with NOT keyword
#[test]
fn sqlite__is_null__with_is_not_null__should_parse() {
  assert_expression!(
    SqliteDialect,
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
