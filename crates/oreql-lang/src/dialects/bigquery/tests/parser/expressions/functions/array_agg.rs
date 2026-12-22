use super::*;

/// BigQuery ARRAY_AGG aggregate function
#[test]
fn bigquery__expr__functions__array_agg__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "ARRAY_AGG(col)",
    r#"(CallExpression
  (Identifier "ARRAY_AGG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// BigQuery ARRAY_AGG(col): basic aggregate, no modifiers
#[test]
fn bigquery__expr__array_agg_basic__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT ARRAY_AGG(col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "ARRAY_AGG")
        (LParen "(")
        (Identifier "col")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// BigQuery ARRAY_AGG(col IGNORE NULLS): IGNORE NULLS modifier
#[test]
fn bigquery__expr__array_agg_ignore_nulls__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT ARRAY_AGG(col IGNORE NULLS) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "ARRAY_AGG")
        (LParen "(")
        (UnaryExpression
          (Identifier "col")
          (Operator
            (Whitespace " ")
            (KeywordIgnore "IGNORE")
            (Whitespace " ")
            (KeywordNulls "NULLS")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// BigQuery ARRAY_AGG(DISTINCT col ORDER BY col): DISTINCT + ORDER BY inside aggregate
#[test]
fn bigquery__expr__array_agg_distinct_order_by__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT ARRAY_AGG(DISTINCT col ORDER BY col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "ARRAY_AGG")
        (LParen "(")
        (SetQuantifier
          (KeywordDistinct "DISTINCT"))
        (Whitespace " ")
        (Identifier "col")
        (OrderByClause
          (Whitespace " ")
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "col")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
