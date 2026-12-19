use super::*;

#[test]
fn base__alter_table_alter_column_type() {
  assert_tree!(
    "ALTER TABLE t ALTER COLUMN name TYPE INT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (ColumnReference
    (Whitespace " ")
    (Identifier "name"))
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
  (TableReference
    (Whitespace " ")
    (Identifier "v1"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "v2")))"#
  );
}
