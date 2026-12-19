use super::*;

/// ALTER TABLE DROP COLUMN to remove a column
#[test]
fn sqlite__drop_column() {
  assert_tree!(
    SqliteDialect,
    "ALTER TABLE t DROP COLUMN c",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (Whitespace " ")
  (Identifier "c"))"#
  );
}
