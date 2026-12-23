use super::*;

#[test]
fn tsql__alter_table__add_column__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t ADD c INT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "c")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))))"#
  );
}
