use super::*;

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

/// BETWEEN SYMMETRIC: symmetric range predicate (order-independent)
#[test]
fn postgres__between_symmetric__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x BETWEEN SYMMETRIC 10 AND 1",
    r#"(BetweenExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordBetween "BETWEEN")
  (Whitespace " ")
  (KeywordSymmetric "SYMMETRIC")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (Whitespace " ")
  (KeywordAnd "AND")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}

/// NOT BETWEEN SYMMETRIC
#[test]
fn postgres__not_between_symmetric__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x NOT BETWEEN SYMMETRIC 10 AND 1",
    r#"(BetweenExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordBetween "BETWEEN")
  (Whitespace " ")
  (KeywordSymmetric "SYMMETRIC")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (Whitespace " ")
  (KeywordAnd "AND")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}
