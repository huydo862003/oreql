use super::*;

#[test]
fn tsql__alter_table__rename_to__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t RENAME TO t2",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "t2")))"#
  );
}

#[test]
fn tsql__alter_table__rename_column__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t RENAME COLUMN old_col TO new_col",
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
    (Identifier "old_col")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_col")))"#
  );
}
