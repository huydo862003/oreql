use super::*;

/// DuckDB GROUP BY UNNEST(list_col): group by list elements
#[test]
fn duckdb__select__group_by_unnest__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT SUM(val) FROM t GROUP BY UNNEST(tags)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "val")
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
    (CallExpression
      (Whitespace " ")
      (KeywordUnnest "UNNEST")
      (LParen "(")
      (Identifier "tags")
      (RParen ")"))))"#
  );
}

/// DuckDB GROUP BY ALL: auto-detect non-aggregated columns
#[test]
fn duckdb__select__group_by_all__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT dept, SUM(salary) FROM t GROUP BY ALL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "salary")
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
    (SetQuantifier
      (Whitespace " ")
      (KeywordAll "ALL"))))"#
  );
}
