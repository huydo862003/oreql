use super::*;

#[test]
fn tsql__select__top_with_ties__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT TOP (5) WITH TIES id, score FROM dbo.t ORDER BY score DESC",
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
    (ColumnReference
      (Whitespace " ")
      (Identifier "id"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "score")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "dbo")
        (Dot ".")
        (Identifier "t"))))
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
