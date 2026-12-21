use super::*;

/// EXPLAIN with a SELECT statement
#[test]
fn postgres__explain__with_select__should_parse() {
  assert_tree!(
    PostgresDialect,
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
