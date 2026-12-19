use super::*;

#[test]
fn tsql__commands__sp_rename__should_parse() {
  assert_tree!(
    TsqlDialect,
    "EXEC sp_rename 'dbo.t.old_col', 'new_col', 'COLUMN'",
    r#"(ExecStatement
  (KeywordExec "EXEC")
  (Whitespace " ")
  (Identifier "sp_rename")
  (StringLiteral
    (Whitespace " ")
    (String "'dbo.t.old_col'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'new_col'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'COLUMN'")))"#
  );
}
