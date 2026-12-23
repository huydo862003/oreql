use super::*;

/// ALTER TABLE RENAME COLUMN for renaming a column
#[test]
fn sqlite__alter_table__rename_column__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ALTER TABLE t RENAME COLUMN a TO b",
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
    (Identifier "a")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "b")))"#
  );
}
