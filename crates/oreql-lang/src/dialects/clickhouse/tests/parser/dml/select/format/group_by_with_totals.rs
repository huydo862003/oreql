use super::*;

/// ClickHouse `GROUP BY col WITH TOTALS` modifier
#[test]
fn clickhouse__select__group_by_with_totals__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT id FROM t GROUP BY id WITH TOTALS",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "id")
    (WithTotalsClause
      (Whitespace " ")
      (KeywordWith "WITH")
      (Whitespace " ")
      (KeywordTotals "TOTALS"))))"#
  );
}

/// ClickHouse `GROUP BY col WITH ROLLUP` modifier
#[test]
fn clickhouse__select__group_by_with_rollup__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT a, SUM(b) FROM t GROUP BY a WITH ROLLUP",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "b")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "a")
    (WithRollupClause
      (Whitespace " ")
      (KeywordWith "WITH")
      (Whitespace " ")
      (KeywordRollup "ROLLUP"))))"#
  );
}

/// ClickHouse `GROUP BY cols WITH CUBE` modifier
#[test]
fn clickhouse__select__group_by_with_cube__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT a, SUM(b) FROM t GROUP BY a, b WITH CUBE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "b")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (WithCubeClause
      (Whitespace " ")
      (KeywordWith "WITH")
      (Whitespace " ")
      (KeywordCube "CUBE"))))"#
  );
}

/// ClickHouse `LIMIT n BY expr`: limit per group clause
#[test]
fn clickhouse__select__limit_by__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT a FROM t LIMIT 1 BY a",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (LimitByClause
      (Whitespace " ")
      (KeywordBy "BY")
      (Whitespace " ")
      (Identifier "a"))))"#
  );
}
