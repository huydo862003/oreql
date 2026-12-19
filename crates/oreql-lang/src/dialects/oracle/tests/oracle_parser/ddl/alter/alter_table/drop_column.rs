use super::*;

#[test]
fn oracle__alter_table__drop_column__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t DROP COLUMN name",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (Whitespace " ")
  (Identifier "name"))"#
  );
}
