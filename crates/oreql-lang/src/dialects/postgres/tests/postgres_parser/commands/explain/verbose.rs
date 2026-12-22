use super::*;

/// EXPLAIN VERBOSE SELECT
#[test]
fn postgres__explain__verbose_with_select__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN VERBOSE SELECT a FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordVerbose "VERBOSE")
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
