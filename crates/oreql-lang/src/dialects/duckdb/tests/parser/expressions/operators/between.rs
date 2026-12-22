use super::*;

/// BETWEEN SYMMETRIC: symmetric range predicate
#[test]
fn duckdb__expr__between_symmetric__should_parse() {
  assert_expression!(
    DuckdbDialect,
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
fn duckdb__expr__not_between_symmetric__should_parse() {
  assert_expression!(
    DuckdbDialect,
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
