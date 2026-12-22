use super::*;

/// Spark query hints parsed as BlockComment tokens
#[test]
fn spark__select__query_hints__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT /*+ BROADCAST(t) */ * FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (BlockComment "/*+ BROADCAST(t) */")
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
