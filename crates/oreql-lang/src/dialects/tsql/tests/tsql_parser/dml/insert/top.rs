use super::*;

#[test]
fn tsql__insert__top_percent__should_parse() {
  assert_tree!(
    TsqlDialect,
    "INSERT TOP (10) INTO dbo.t (id) SELECT id FROM dbo.src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (TopClause
    (Whitespace " ")
    (KeywordTop "TOP")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "10"))
      (RParen ")")))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (DotExpression
      (Whitespace " ")
      (Identifier "dbo")
      (Dot ".")
      (Identifier "t"))
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "dbo")
          (Dot ".")
          (Identifier "src"))))))"#
  );
}
