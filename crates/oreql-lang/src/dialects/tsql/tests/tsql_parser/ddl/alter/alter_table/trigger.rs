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
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (TsqlAlterEnableDisableClause
    (Whitespace " ")
    (KeywordDisable "DISABLE")
    (Whitespace " ")
    (KeywordTrigger "TRIGGER")
    (Whitespace " ")
    (KeywordAll "ALL")))"#
  );
}
