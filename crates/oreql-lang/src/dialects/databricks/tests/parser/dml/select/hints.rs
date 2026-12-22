use super::*;

/// Databricks query hint /*+ BROADCAST(t) */ broadcast join hint (parsed as BlockComment)
#[test]
fn databricks__select__broadcast_hint__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT /*+ BROADCAST(t) */ * FROM t JOIN s ON t.id = s.id",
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
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "s"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "s")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}

/// Databricks query hint /*+ REPARTITION(n) */ repartition hint (parsed as BlockComment)
#[test]
fn databricks__select__repartition_hint__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT /*+ REPARTITION(4) */ * FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (BlockComment "/*+ REPARTITION(4) */")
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
