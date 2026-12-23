use super::*;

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
    (DotExpression
      (Whitespace " ")
      (Identifier "dbo")
      (Dot ".")
      (Identifier "t"))
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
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
