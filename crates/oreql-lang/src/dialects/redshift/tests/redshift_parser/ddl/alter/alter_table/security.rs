use super::*;

#[test]
fn redshift__alter_table__row_level_security_on__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ROW LEVEL SECURITY ON",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (RowLevelSecurityClause
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordLevel "LEVEL")
    (Whitespace " ")
    (KeywordSecurity "SECURITY")
    (Whitespace " ")
    (KeywordOn "ON")))"#
  );
}

#[test]
fn redshift__alter_table__row_level_security_off__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ROW LEVEL SECURITY OFF",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (RowLevelSecurityClause
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordLevel "LEVEL")
    (Whitespace " ")
    (KeywordSecurity "SECURITY")
    (Whitespace " ")
    (Identifier "OFF")))"#
  );
}
