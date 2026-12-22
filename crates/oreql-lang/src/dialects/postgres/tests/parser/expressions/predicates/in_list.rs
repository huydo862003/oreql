use super::*;

/// IN expression with literal values
#[test]
fn postgres__in_list__in_expression__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x IN (1, 2, 3)",
    r#"(InExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

/// NOT IN expression with literal values
#[test]
fn postgres__in_list__not_in_expression__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x NOT IN (1, 2, 3)",
    r#"(InExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

/// IN expression with subquery - SubqueryExpression includes parens and FromClause is under SelectStatement
#[test]
fn postgres__in_list__in_subquery__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x IN (SELECT val FROM t)",
    r#"(InExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (SubqueryExpression
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (Whitespace " ")
          (Identifier "val")))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "t")))))
  (RParen ")"))"#
  );
}

/// Row-value IN comparison
#[test]
fn postgres__in__row_value__should_parse() {
  assert_expression!(
    PostgresDialect,
    "(x, y) IN ((1,2), (3,4))",
    r#"(InExpression
  (TupleExpression
    (LParen "(")
    (Identifier "x")
    (Comma ",")
    (Whitespace " ")
    (Identifier "y")
    (RParen ")"))
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (TupleExpression
    (LParen "(")
    (NumberLiteral
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Number "2"))
    (RParen ")"))
  (Comma ",")
  (TupleExpression
    (Whitespace " ")
    (LParen "(")
    (NumberLiteral
      (Number "3"))
    (Comma ",")
    (NumberLiteral
      (Number "4"))
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// Row-value comparison with subquery
#[test]
fn postgres__row_value_comparison__should_parse() {
  assert_expression!(
    PostgresDialect,
    "(a, b) = (SELECT x, y FROM s)",
    r#"(BinaryExpression
  (TupleExpression
    (LParen "(")
    (Identifier "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (RParen ")"))
  (Operator
    (Whitespace " ")
    (Eq "="))
  (SubqueryExpression
    (Whitespace " ")
    (LParen "(")
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (Whitespace " ")
          (Identifier "x")
          (Comma ",")
          (Whitespace " ")
          (Identifier "y")))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "s"))))
    (RParen ")")))"#
  );
}
