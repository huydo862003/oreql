use super::*;

#[test]
fn tsql__alter_table__disable_enable_trigger__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t DISABLE TRIGGER ALL; ALTER TABLE dbo.t ENABLE TRIGGER tr_audit",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (TsqlAlterTableAction
    (Whitespace " ")
    (KeywordDisable "DISABLE")
    (Whitespace " ")
    (KeywordTrigger "TRIGGER")
    (Whitespace " ")
    (KeywordAll "ALL")))"#
  );
}

#[test]
fn tsql__alter_table__rename_table_column_constraint_sp_rename__should_parse() {
  assert_tree!(
    TsqlDialect,
    "EXEC sp_rename 'dbo.t', 't_new'; EXEC sp_rename 'dbo.t.ck_old', 'ck_new', 'OBJECT'",
    r#"(ExecStatement
  (KeywordExec "EXEC")
  (Whitespace " ")
  (Identifier "sp_rename")
  (StringLiteral
    (Whitespace " ")
    (String "'dbo.t'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'t_new'")))"#
  );
}
