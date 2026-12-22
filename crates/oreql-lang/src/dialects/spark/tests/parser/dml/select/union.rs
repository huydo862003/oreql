use super::*;

/// Spark `(SELECT ...) UNION CORRESPONDING (SELECT ...)` - CORRESPONDING set op
#[test]
fn spark__select__union_corresponding__should_parse() {
  assert_tree!(
    SparkDialect,
    "(SELECT a FROM t) UNION CORRESPONDING (SELECT a FROM s)",
    r#"(UnionExpression
  (SubqueryExpression
    (LParen "(")
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (Whitespace " ")
          (Identifier "a")))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "t"))))
    (RParen ")"))
  (Whitespace " ")
  (KeywordUnion "UNION")
  (CorrespondingClause
    (Whitespace " ")
    (KeywordCorresponding "CORRESPONDING"))
  (SubqueryExpression
    (Whitespace " ")
    (LParen "(")
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (Whitespace " ")
          (Identifier "a")))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "s"))))
    (RParen ")")))"#
  );
}
