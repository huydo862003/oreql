use super::*;

/// T-SQL SELECT TOP n WITH TIES: includes tied rows at the boundary
#[test]
fn tsql__select__top_with_ties__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT TOP (5) WITH TIES * FROM t ORDER BY score DESC",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "5"))
        (RParen ")"))
      (Whitespace " ")
      (KeywordWith "WITH")
      (Whitespace " ")
      (KeywordTies "TIES"))
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "score")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC")))))"#
  );
}
