use super::*;

/// PostgreSQL `CLUSTER t USING idx`: cluster a table by an index
#[test]
fn postgres__cluster__table_index__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CLUSTER t USING idx",
    r#"(ClusterStatement
  (KeywordCluster "CLUSTER")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "idx"))"#
  );
}

/// PostgreSQL `CLUSTER`: re-cluster all tables that have previously been clustered
#[test]
fn postgres__cluster__all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CLUSTER",
    r#"(ClusterStatement
  (KeywordCluster "CLUSTER"))"#
  );
}
