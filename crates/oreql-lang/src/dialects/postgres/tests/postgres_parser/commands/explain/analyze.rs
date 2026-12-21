use super::*;

/// EXPLAIN ANALYZE with a SELECT statement
#[test]
fn postgres__explain__analyze_with_select__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN ANALYZE SELECT a FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordAnalyze "ANALYZE")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
