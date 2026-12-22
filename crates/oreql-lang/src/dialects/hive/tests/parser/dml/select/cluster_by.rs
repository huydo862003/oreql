use super::*;

/// Hive CLUSTER BY distributes and sorts data for reducers
#[test]
fn hive__select__cluster_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id FROM t CLUSTER BY region",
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
  (ClusterByClause
    (Whitespace " ")
    (KeywordClusterBy "CLUSTER BY")
    (Whitespace " ")
    (Identifier "region")))"#
  );
}
