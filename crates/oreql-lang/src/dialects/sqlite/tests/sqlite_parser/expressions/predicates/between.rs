use super::*;

/// BETWEEN expression with numeric bounds
#[test]
fn sqlite__between_expression() {
  assert_expression!(
    SqliteDialect,
    "x BETWEEN 1 AND 10",
    r#"(BetweenExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordBetween "BETWEEN")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordAnd "AND")
  (NumberLiteral
    (Whitespace " ")
    (Number "10")))"#
  );
}

/// NOT BETWEEN expression with numeric bounds
#[test]
fn sqlite__not_between_expression() {
  assert_expression!(
    SqliteDialect,
    "x NOT BETWEEN 1 AND 10",
    r#"(BetweenExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordBetween "BETWEEN")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordAnd "AND")
  (NumberLiteral
    (Whitespace " ")
    (Number "10")))"#
  );
}
