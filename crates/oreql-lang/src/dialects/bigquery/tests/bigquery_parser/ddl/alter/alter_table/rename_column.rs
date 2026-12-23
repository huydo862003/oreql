use super::*;

#[test]
fn bigquery__alter_table__rename_column__should_parse() {
  assert_tree!(
    BigqueryDialect,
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
