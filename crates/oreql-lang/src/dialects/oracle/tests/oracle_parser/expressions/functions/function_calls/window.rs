use super::*;

#[test]
fn oracle__window_row_number__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "ROW_NUMBER() OVER (PARTITION BY dept ORDER BY sal)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "ROW_NUMBER")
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
        (Identifier "sal")))
    (RParen ")")))"#
  );
}

#[test]
fn oracle__lag__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__lead__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__first_value__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__nth_value__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__last_value__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__range_between__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__cume_dist__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__percent_rank__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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

#[test]
fn oracle__filter_over__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "SUM(x) FILTER (WHERE x > 0) OVER ()",
    r#"(WindowCallExpression
  (FilterExpression
    (CallExpression
      (Identifier "SUM")
      (LParen "(")
      (Identifier "x")
      (RParen ")"))
    (Whitespace " ")
    (KeywordFilter "FILTER")
    (Whitespace " ")
    (LParen "(")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (RParen ")")))"#
  );
}
