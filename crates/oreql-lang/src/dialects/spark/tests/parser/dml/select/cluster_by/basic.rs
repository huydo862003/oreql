use super::*;

/// Spark SQL CLUSTER BY distributes data into partitions before sorting
#[test]
fn spark__select__cluster_by__basic__should_parse() {
  assert_tree!(
    SparkDialect,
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
