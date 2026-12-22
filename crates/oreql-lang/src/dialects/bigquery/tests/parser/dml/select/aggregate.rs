use super::*;

/// BigQuery `ARRAY_AGG(x ORDER BY x LIMIT 5)` - ORDER BY and LIMIT inside aggregate function
#[test]
fn bigquery__select__array_agg_order_by_limit() {
  assert_tree!(
    BigqueryDialect,
    "SELECT ARRAY_AGG(x ORDER BY x LIMIT 5) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "ARRAY_AGG")
        (LParen "(")
        (Identifier "x")
        (OrderByClause
          (Whitespace " ")
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "x")))
        (LimitClause
          (Whitespace " ")
          (KeywordLimit "LIMIT")
          (NumberLiteral
            (Whitespace " ")
            (Number "5")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// BigQuery ANY_VALUE(x HAVING MAX y) - aggregate with HAVING MAX filter
#[test]
fn bigquery__select__any_value_having_max__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT ANY_VALUE(x HAVING MAX y) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "ANY_VALUE")
        (LParen "(")
        (Identifier "x")
        (HavingClause
          (Whitespace " ")
          (KeywordHaving "HAVING")
          (Whitespace " ")
          (Identifier "MAX")
          (Whitespace " ")
          (Identifier "y"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// BigQuery APPROX_TOP_SUM(expr, weight, number) aggregate function
#[test]
fn bigquery__select__approx_top_sum__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT APPROX_TOP_SUM(x, weight, 10) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "APPROX_TOP_SUM")
        (LParen "(")
        (Identifier "x")
        (Comma ",")
        (Whitespace " ")
        (Identifier "weight")
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "10"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// BigQuery `SUM(x RESPECT NULLS)` aggregate with RESPECT NULLS modifier
#[test]
fn bigquery__select__measure_aggregate__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT SUM(x RESPECT NULLS) AS total FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "SUM")
          (LParen "(")
          (UnaryExpression
            (Identifier "x")
            (Operator
              (Whitespace " ")
              (KeywordRespect "RESPECT")
              (Whitespace " ")
              (KeywordNulls "NULLS")))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "total"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
