use super::*;

/// Databricks direct delta file reference in FROM clause
#[test]
fn databricks__select__delta_file_reference__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT * FROM delta.`/path/to/table`",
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
      (DotExpression
        (Whitespace " ")
        (KeywordDelta "delta")
        (Dot ".")
        (Identifier "`/path/to/table`")))))"#
  );
}

/// Databricks direct parquet file reference in FROM clause
#[test]
fn databricks__select__parquet_file_reference__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT * FROM parquet.`/path/to/file`",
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
      (DotExpression
        (Whitespace " ")
        (Identifier "parquet")
        (Dot ".")
        (Identifier "`/path/to/file`")))))"#
  );
}
