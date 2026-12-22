use super::*;

#[test]
fn base__alter_table__with_rename_column__should_parse() {
  assert_tree!(
    "ALTER TABLE t RENAME COLUMN old TO new",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableRenameColumnClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "old")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new")))"#
  );
}

#[test]
fn base__alter_table__rename_column_schema_qualified__should_parse() {
  assert_tree!(
    "ALTER TABLE sales.t RENAME COLUMN amount TO total",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "t"))
  (AlterTableRenameColumnClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "amount")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "total")))"#
  );
}
