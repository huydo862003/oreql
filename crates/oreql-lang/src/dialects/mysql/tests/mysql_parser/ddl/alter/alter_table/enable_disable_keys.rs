use super::*;

#[test]
fn mysql__alter_table__enable_keys__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ENABLE KEYS",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterEnableKeysClause
    (Whitespace " ")
    (KeywordEnable "ENABLE")
    (Whitespace " ")
    (KeywordKeys "KEYS")))"#
  );
}

#[test]
fn mysql__alter_table__disable_keys__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t DISABLE KEYS",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterDisableKeysClause
    (Whitespace " ")
    (KeywordDisable "DISABLE")
    (Whitespace " ")
    (KeywordKeys "KEYS")))"#
  );
}
