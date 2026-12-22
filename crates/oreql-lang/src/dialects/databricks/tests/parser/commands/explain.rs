use super::*;

/// Databricks supports EXPLAIN to show query execution plan
#[test]
fn databricks__commands__explain__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "EXPLAIN SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
