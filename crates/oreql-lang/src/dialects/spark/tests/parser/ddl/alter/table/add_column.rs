use super::*;

#[test]
fn spark__alter_table__add_column__should_parse() {
  assert_tree!(
    SparkDialect,
    "ALTER TABLE t ADD COLUMN a INT",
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
      (Identifier "a")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))))"#
  );
}
