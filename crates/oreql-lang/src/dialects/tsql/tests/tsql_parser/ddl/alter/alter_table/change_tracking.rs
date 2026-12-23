use super::*;

#[test]
fn tsql__alter_table__enable_change_tracking__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t ENABLE CHANGE_TRACKING WITH (TRACK_COLUMNS_UPDATED = ON)",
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
    (KeywordEnable "ENABLE")
    (Whitespace " ")
    (Identifier "CHANGE_TRACKING")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "TRACK_COLUMNS_UPDATED")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (KeywordOn "ON"))
    (RParen ")")))"#
  );
}
