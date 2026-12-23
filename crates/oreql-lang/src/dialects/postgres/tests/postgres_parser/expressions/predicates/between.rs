use super::*;

/// BETWEEN expression
#[test]
fn postgres__between__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// NOT BETWEEN expression
#[test]
fn postgres__between__not_between__should_parse() {
  assert_expression!(
    PostgresDialect,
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
fn postgres__between_and_compound__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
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
