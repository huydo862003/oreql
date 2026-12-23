use super::*;

/// OVERLAPS predicate
#[test]
fn base__overlaps__basic__should_parse() {
  assert_expression!(
    "(1, 2) OVERLAPS (3, 4)",
    r#"(OverlapsExpression
  (TupleExpression
    (LParen "(")
    (NumberLiteral
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordOverlaps "OVERLAPS")
  (TupleExpression
    (Whitespace " ")
    (LParen "(")
    (NumberLiteral
      (Number "3"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "4"))
    (RParen ")")))"#
  );
}

#[test]
fn base__between__not_between__should_parse() {
  assert_expression!(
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

/// BETWEEN expression
#[test]
fn base__between__between_expression__should_parse() {
  assert_expression!(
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

/// BETWEEN SYMMETRIC predicate - ISO SQL T461 symmetric range
#[test]
fn base__between__between_symmetric__should_parse() {
  assert_expression!(
    "x BETWEEN SYMMETRIC 1 AND 10",
    r#"(BetweenExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordBetween "BETWEEN")
  (Whitespace " ")
  (KeywordSymmetric "SYMMETRIC")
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

/// NOT BETWEEN SYMMETRIC predicate - ISO SQL T461
#[test]
fn base__between__not_between_symmetric__should_parse() {
  assert_expression!(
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
