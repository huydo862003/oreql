use super::*;

#[test]
fn mysql__alter_table__change_column_positioning__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t CHANGE COLUMN old_c new_c INT FIRST",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterChangeColumnClause
    (Whitespace " ")
    (KeywordChange "CHANGE")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "old_c")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "new_c")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))
    (Whitespace " ")
    (KeywordFirst "FIRST")))"#
  );
}
