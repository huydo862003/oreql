use super::*;

#[test]
fn databricks__select__cluster_by_multi__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT id FROM t CLUSTER BY region, dt",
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
    (Identifier "region")
    (Comma ",")
    (Whitespace " ")
    (Identifier "dt")))"#
  );
}
