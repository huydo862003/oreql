use super::*;

/// Spark `EXPLAIN COST SELECT ...` shows the query plan with cost statistics
#[test]
fn spark__commands__explain__cost__should_parse() {
  assert_tree!(
    SparkDialect,
    "EXPLAIN COST SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordCost "COST")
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
