use super::*;

#[test]
fn base__alter_table_alter_column_type() {
  assert_tree!(
    "ALTER TABLE t ALTER COLUMN name TYPE INT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (Whitespace " ")
  (Identifier "name")
  (Whitespace " ")
  (KeywordType "TYPE")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT")))"#
  );
}

#[test]
fn base__alter_view_rename_to() {
  assert_tree!(
    "ALTER VIEW v1 RENAME TO v2",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v1")
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "v2"))"#
  );
}
