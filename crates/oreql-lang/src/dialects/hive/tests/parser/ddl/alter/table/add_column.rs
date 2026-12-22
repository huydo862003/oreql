use super::*;

/// Hive ALTER TABLE ... ADD COLUMN and ADD COLUMNS
#[test]
fn hive__alter_table__add_column__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ADD COLUMN c INT",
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
        (KeywordInt "INT")))))"#
  );
}

/// Hive ALTER TABLE ... ADD COLUMNS (multiple columns)
#[test]
fn hive__alter_table__add_columns__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ADD COLUMNS (c1 INT, c2 STRING)",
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
    (KeywordColumns "COLUMNS")
    (Whitespace " ")
    (LParen "(")
    (ColumnDefinition
      (Identifier "c1")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))
    (Comma ",")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "c2")
      (DataType
        (Whitespace " ")
        (KeywordString "STRING")))
    (RParen ")")))"#
  );
}
