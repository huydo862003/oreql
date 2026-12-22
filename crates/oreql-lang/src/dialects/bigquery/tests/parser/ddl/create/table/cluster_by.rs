use super::*;

/// BigQuery CREATE TABLE IF NOT EXISTS
#[test]
fn bigquery__create_table__if_not_exists__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE IF NOT EXISTS t (id INT64)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (RParen ")"))"#
  );
}

/// BigQuery CREATE TABLE CLUSTER BY with multiple columns (up to 4 supported)
#[test]
fn bigquery__create_table__cluster_by__multi_column__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (id INT64) CLUSTER BY col1, col2, col3",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (RParen ")")
  (ClusterByProperty
    (Whitespace " ")
    (KeywordClusterBy "CLUSTER BY")
    (Whitespace " ")
    (Identifier "col1")
    (Comma ",")
    (Whitespace " ")
    (Identifier "col2")
    (Comma ",")
    (Whitespace " ")
    (Identifier "col3")))"#
  );
}

/// BigQuery CREATE TABLE with CLUSTER BY
#[test]
fn bigquery__create_table__cluster_by__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (id INT64) CLUSTER BY id",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (RParen ")")
  (ClusterByProperty
    (Whitespace " ")
    (KeywordClusterBy "CLUSTER BY")
    (Whitespace " ")
    (Identifier "id")))"#
  );
}
