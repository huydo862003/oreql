use super::*;

/// ALTER TABLE ALTER COLUMN SET NOT NULL adds not-null constraint
#[test]
fn mysql__alter_table__alter_column_set_not_null() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ALTER COLUMN c SET NOT NULL",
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
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordNull "NULL"))"#
  );
}
