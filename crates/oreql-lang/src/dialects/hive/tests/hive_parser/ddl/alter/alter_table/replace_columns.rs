use super::*;

#[test]
fn hive__alter_table__replace_columns__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ALTER TABLE t REPLACE COLUMNS (id INT, name STRING)"#,
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordColumn "COLUMNS")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordText "STRING")))
  (RParen ")"))"#
  );
}
