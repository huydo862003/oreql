use super::*;

/// ALTER TABLE ADD COLUMN with a data type
#[test]
fn sqlite__add_column() {
  assert_tree!(
    SqliteDialect,
    "ALTER TABLE t ADD COLUMN c TEXT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))))"#
  );
}
