use super::*;

/// ClickHouse `quantile(0.5)(col)` approximate percentile function
#[test]
fn clickhouse__expr__quantile__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "quantile(0.5)(col)",
    r#"(CallExpression
  (CallExpression
    (Identifier "quantile")
    (LParen "(")
    (NumberLiteral
      (Number "0.5"))
    (RParen ")"))
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// ClickHouse `quantile(0.5)(col)`: parameterized aggregate (curried call syntax)
#[test]
fn clickhouse__expr__quantile_parameterized_aggregate__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT quantile(0.5)(col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "quantile")
          (LParen "(")
          (NumberLiteral
            (Number "0.5"))
          (RParen ")"))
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
