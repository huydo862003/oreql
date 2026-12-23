use super::*;

#[test]
fn oracle__alter_table__rename_column__should_parse() {
  assert_tree!(
    OracleDialect,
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
    (KeywordA "a")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "b")))"#
  );
}
