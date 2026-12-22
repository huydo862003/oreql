use super::*;

#[test]
fn hive__alter_table__add_columns__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ALTER TABLE t ADD COLUMNS (score DOUBLE)"#,
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordColumn "COLUMNS")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "score")
    (DataType
      (Whitespace " ")
      (KeywordDouble "DOUBLE")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__alter_table__add_multiple_columns__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ALTER TABLE t ADD COLUMNS (score DOUBLE, label STRING)"#,
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordColumn "COLUMNS")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "score")
    (DataType
      (Whitespace " ")
      (KeywordDouble "DOUBLE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "label")
    (DataType
      (Whitespace " ")
      (KeywordText "STRING")))
  (RParen ")"))"#
  );
}
