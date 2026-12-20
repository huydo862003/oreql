use super::*;

/// ALTER TABLE RENAME TO for renaming a table
#[test]
fn mysql__rename_table() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t RENAME TO new_t",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "new_t"))"#
  );
}
