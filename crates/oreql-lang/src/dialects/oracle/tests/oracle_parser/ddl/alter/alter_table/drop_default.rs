use super::*;

#[test]
fn oracle__alter_table__drop_default__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ALTER COLUMN a DROP DEFAULT",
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
    (KeywordA "a"))
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDefault "DEFAULT"))"#
  );
}
