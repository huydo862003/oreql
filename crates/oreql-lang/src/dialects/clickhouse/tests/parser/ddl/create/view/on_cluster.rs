use super::*;

/// ClickHouse `CREATE VIEW ... ON CLUSTER cluster_name AS SELECT ...`
#[test]
fn clickhouse__create_view__on_cluster__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE VIEW v ON CLUSTER my_cluster AS SELECT id FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordCluster "CLUSTER")
  (Whitespace " ")
  (Identifier "my_cluster")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
