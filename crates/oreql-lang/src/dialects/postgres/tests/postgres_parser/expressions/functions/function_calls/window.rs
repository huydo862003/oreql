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
fn postgres__lead__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "LEAD(sal, 1) OVER (ORDER BY hire_date)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "LEAD")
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
fn postgres__first_value__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "FIRST_VALUE(col) OVER (PARTITION BY grp ORDER BY ord)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "FIRST_VALUE")
    (LParen "(")
    (Identifier "col")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "grp"))
    (OrderByClause
      (Whitespace " ")
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "ord")))
    (RParen ")")))"#
  );
}

#[test]
fn postgres__nth_value__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "NTH_VALUE(col, 2) OVER (ORDER BY ord)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "NTH_VALUE")
    (LParen "(")
    (Identifier "col")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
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
        (Identifier "ord")))
    (RParen ")")))"#
  );
}

#[test]
fn postgres__last_value__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "LAST_VALUE(col) OVER (PARTITION BY grp ORDER BY ord)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "LAST_VALUE")
    (LParen "(")
    (Identifier "col")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "grp"))
    (OrderByClause
      (Whitespace " ")
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "ord")))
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

#[test]
fn postgres__cume_dist__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CUME_DIST() OVER (ORDER BY sal)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "CUME_DIST")
    (LParen "(")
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
        (Identifier "sal")))
    (RParen ")")))"#
  );
}

#[test]
fn postgres__percent_rank__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "PERCENT_RANK() OVER (ORDER BY sal)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "PERCENT_RANK")
    (LParen "(")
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
        (Identifier "sal")))
    (RParen ")")))"#
  );
}
