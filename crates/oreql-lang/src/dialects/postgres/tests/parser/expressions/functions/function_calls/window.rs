use super::*;

#[test]
fn postgres__window_rank__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "RANK() OVER (PARTITION BY dept ORDER BY sal DESC)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "RANK")
    (LParen "(")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "dept"))
    (OrderByClause
      (Whitespace " ")
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "sal")
        (OrderByQualifier
          (Whitespace " ")
          (KeywordDesc "DESC"))))
    (RParen ")")))"#
  );
}

#[test]
fn postgres__lag__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "LAG(sal, 1) OVER (ORDER BY hire_date)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "LAG")
    (LParen "(")
    (Identifier "sal")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "hire_date")))
    (RParen ")")))"#
  );
}

#[test]
fn postgres__range_between__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "SUM(x) OVER (PARTITION BY dept ORDER BY sal RANGE BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "SUM")
    (LParen "(")
    (Identifier "x")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "dept"))
    (OrderByClause
      (Whitespace " ")
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "sal")))
    (WindowFrame
      (Whitespace " ")
      (KeywordRange "RANGE")
      (Whitespace " ")
      (KeywordBetween "BETWEEN")
      (WindowFrameBound
        (Whitespace " ")
        (KeywordUnbounded "UNBOUNDED")
        (Whitespace " ")
        (KeywordPreceding "PRECEDING"))
      (Whitespace " ")
      (KeywordAnd "AND")
      (WindowFrameBound
        (Whitespace " ")
        (KeywordCurrentRow "CURRENT ROW")))
    (RParen ")")))"#
  );
}
