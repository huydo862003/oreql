use super::*;

/// Databricks CREATE TABLE with liquid clustering CLUSTER BY
#[test]
fn databricks__create_table__cluster_by__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (id INT) CLUSTER BY (id)",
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
      (KeywordInt "INT")))
  (RParen ")")
  (ClusterByProperty
    (Whitespace " ")
    (KeywordClusterBy "CLUSTER BY")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))))"#
  );
}

/// Databricks CREATE TABLE with CLUSTERED BY INTO BUCKETS (hash bucketing)
#[test]
fn databricks__create_table__clustered_by_buckets__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (id INT) CLUSTERED BY (id) INTO 10 BUCKETS",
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
      (KeywordInt "INT")))
  (RParen ")")
  (ClusteredByProperty
    (Whitespace " ")
    (KeywordClusteredBy "CLUSTERED BY")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))
    (Whitespace " ")
    (KeywordInto "INTO")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))
    (Whitespace " ")
    (KeywordBuckets "BUCKETS")))"#
  );
}
