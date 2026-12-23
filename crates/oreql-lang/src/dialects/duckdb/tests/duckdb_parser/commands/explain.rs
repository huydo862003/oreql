use super::*;

#[test]
fn duckdb__explain__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "EXPLAIN SELECT a FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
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

#[test]
fn duckdb__explain__analyze__should_parse() {
  assert_tree!(
    DuckdbDialect,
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
