use super::*;

/// ALTER TABLE DROP COLUMN to remove a column
#[test]
fn sqlite__alter_table__drop_column__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ALTER TABLE t DROP COLUMN c",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropColumnClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")))"#
  );
}
