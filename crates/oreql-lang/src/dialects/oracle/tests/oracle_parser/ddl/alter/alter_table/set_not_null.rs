use super::*;

#[test]
fn oracle__alter_table__set_not_null__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ALTER COLUMN a SET NOT NULL",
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
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordNull "NULL"))"#
  );
}
