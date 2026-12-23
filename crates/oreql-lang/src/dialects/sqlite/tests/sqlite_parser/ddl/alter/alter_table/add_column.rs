use super::*;

/// ALTER TABLE ADD COLUMN with a data type
#[test]
fn sqlite__alter_table__add_column__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ALTER TABLE t ADD COLUMN c TEXT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "c")
      (DataType
        (Whitespace " ")
        (KeywordText "TEXT")))))"#
  );
}
