use super::*;

#[test]
fn bigquery__alter_table__add_column__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "ALTER TABLE t ADD COLUMN a INT64",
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
        (KeywordInt64 "INT64")))))"#
  );
}
