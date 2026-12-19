use super::*;

#[test]
fn tsql__exec_procedure__should_parse() {
  assert_tree!(
    TsqlDialect,
    "EXEC dbo.usp_get_user 1",
    r#"(ExecStatement
  (KeywordExec "EXEC")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "usp_get_user"))
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}

#[test]
fn tsql__begin_commit_tran__should_parse() {
  assert_tree!(
    TsqlDialect,
    "BEGIN TRANSACTION",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}
