use super::*;

/// Databricks SELECT ... FROM t TABLESAMPLE (10 PERCENT)
#[test]
fn databricks__select__tablesample_percent__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT * FROM t TABLESAMPLE (10 PERCENT)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableSampleExpression
        (Whitespace " ")
        (Identifier "t")
        (TableSampleClause
          (Whitespace " ")
          (KeywordTableSample "TABLESAMPLE")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (Whitespace " ")
          (KeywordPercent "PERCENT")
          (RParen ")"))))))"#
  );
}

/// Databricks SELECT ... FROM t TABLESAMPLE (100 ROWS)
#[test]
fn databricks__select__tablesample_rows__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT * FROM t TABLESAMPLE (100 ROWS)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableSampleExpression
        (Whitespace " ")
        (Identifier "t")
        (TableSampleClause
          (Whitespace " ")
          (KeywordTableSample "TABLESAMPLE")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "100"))
          (Whitespace " ")
          (KeywordRows "ROWS")
          (RParen ")"))))))"#
  );
}
