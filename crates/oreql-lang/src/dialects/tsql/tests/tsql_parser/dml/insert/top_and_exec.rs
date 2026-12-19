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
    (TableReference
      (Whitespace " ")
      (Identifier "dbo")
      (Dot ".")
      (Identifier "t"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "id"))
    (RParen ")"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (ColumnReference
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "dbo")
          (Dot ".")
          (Identifier "src"))))))"#
  );
}

#[test]
fn tsql__insert__exec_procedure__should_parse() {
  assert_tree!(
    TsqlDialect,
    "INSERT INTO dbo.t (id) EXEC dbo.get_ids",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "dbo")
      (Dot ".")
      (Identifier "t"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "id"))
    (RParen ")"))
  (ExecStatement
    (Whitespace " ")
    (KeywordExec "EXEC")
    (DotExpression
      (Whitespace " ")
      (Identifier "dbo")
      (Dot ".")
      (Identifier "get_ids"))))"#
  );
}
