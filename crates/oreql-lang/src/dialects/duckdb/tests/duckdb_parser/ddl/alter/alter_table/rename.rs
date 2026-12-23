use super::*;

#[test]
fn duckdb__alter_table__rename_column__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t RENAME COLUMN old_name TO new_name",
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
    (Identifier "old_name")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_name")))"#
  );
}

#[test]
fn duckdb__alter_table__rename_table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t RENAME TO new_t",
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
    (Identifier "new_t")))"#
  );
}
