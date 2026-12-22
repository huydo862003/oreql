use super::*;

/// Spark `EXPLAIN EXTENDED SELECT ...` shows extended query execution plan with parsed/analyzed/optimized logical plans
#[test]
fn spark__commands__explain__extended__should_parse() {
  assert_tree!(
    SparkDialect,
    "EXPLAIN EXTENDED SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordExtended "EXTENDED")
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
