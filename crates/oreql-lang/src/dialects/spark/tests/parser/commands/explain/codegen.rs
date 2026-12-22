use super::*;

/// Spark `EXPLAIN CODEGEN SELECT ...` shows the generated Java bytecode for the query plan
#[test]
fn spark__commands__explain__codegen__should_parse() {
  assert_tree!(
    SparkDialect,
    "EXPLAIN CODEGEN SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordCodegen "CODEGEN")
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
