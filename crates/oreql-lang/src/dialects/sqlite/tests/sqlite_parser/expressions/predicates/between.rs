use super::*;

/// BETWEEN expression with numeric bounds
#[test]
fn sqlite__between_expression__basic__should_parse() {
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
fn sqlite__not_between_expression__basic__should_parse() {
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

#[test]
fn sqlite__between_and_compound__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x BETWEEN 1 AND 10 AND y > 0",
    r#"(BinaryExpression
  (BetweenExpression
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
      (Number "10")))
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "y")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0"))))"#
  );
}
