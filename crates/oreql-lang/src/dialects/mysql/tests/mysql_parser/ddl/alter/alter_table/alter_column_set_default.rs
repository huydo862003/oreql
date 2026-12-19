use super::*;

/// ALTER TABLE ALTER COLUMN SET DEFAULT sets a column default
#[test]
fn mysql__alter_table__alter_column_set_default() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ALTER COLUMN c SET DEFAULT 0",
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
    (Identifier "c"))
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (NumberLiteral
    (Whitespace " ")
    (Number "0")))"#
  );
}
