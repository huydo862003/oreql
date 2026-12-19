use super::*;

/// ALTER TABLE RENAME COLUMN for renaming a column
#[test]
fn sqlite__rename_column() {
  assert_tree!(
    SqliteDialect,
    "ALTER TABLE t RENAME COLUMN a TO b",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (Whitespace " ")
  (Identifier "a")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
