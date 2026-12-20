use super::*;

/// ALTER TABLE RENAME TO for renaming a table
#[test]
fn sqlite__rename_table() {
  assert_tree!(
    SqliteDialect,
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
