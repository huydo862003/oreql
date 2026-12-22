use super::*;

#[test]
fn duckdb__alter_table__add_column__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t ADD COLUMN a INTEGER",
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
        (KeywordInteger "INTEGER")))))"#
  );
}
