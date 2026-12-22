use super::*;

/// Spark `EXPLAIN FORMATTED SELECT ...` shows the query plan in a formatted tabular style
#[test]
fn spark__commands__explain__formatted__should_parse() {
  assert_tree!(
    SparkDialect,
    "EXPLAIN FORMATTED SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordFormatted "FORMATTED")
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
