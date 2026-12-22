use super::*;

/// ClickHouse CREATE TABLE ON CLUSTER for distributed DDL
#[test]
fn clickhouse__create_table__on_cluster__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t ON CLUSTER my_cluster (id Int64) ENGINE=MergeTree()",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordCluster "CLUSTER")
  (Whitespace " ")
  (Identifier "my_cluster")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "Int64")))
  (RParen ")")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Eq "=")
    (CallExpression
      (Identifier "MergeTree")
      (LParen "(")
      (RParen ")"))))"#
  );
}
