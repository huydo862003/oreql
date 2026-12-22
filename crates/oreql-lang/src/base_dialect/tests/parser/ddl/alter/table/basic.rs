use super::*;

#[test]
fn base__alter_table__alter_column_type__should_parse() {
  assert_tree!(
    "ALTER TABLE t ALTER COLUMN name TYPE INT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "name")
    (AlterColumnType
      (Whitespace " ")
      (KeywordType "TYPE")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))))"#
  );
}

#[test]
fn base__alter_view__rename_to__should_parse() {
  assert_tree!(
    "ALTER VIEW v1 RENAME TO v2",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v1")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "v2")))"#
  );
}
