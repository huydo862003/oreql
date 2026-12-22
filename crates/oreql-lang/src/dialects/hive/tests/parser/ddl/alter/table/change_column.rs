use super::*;

/// Hive ALTER TABLE ... CHANGE column rename with new type
#[test]
fn hive__alter_table__change_column__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t CHANGE old_col new_col STRING",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableChangeColumnClause
    (Whitespace " ")
    (KeywordChange "CHANGE")
    (Whitespace " ")
    (Identifier "old_col")
    (Whitespace " ")
    (Identifier "new_col")
    (DataType
      (Whitespace " ")
      (KeywordString "STRING"))))"#
  );
}

/// Hive ALTER TABLE ... REPLACE COLUMNS redefines all columns
#[test]
fn hive__alter_table__replace_columns__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t REPLACE COLUMNS (a INT, b STRING)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterReplaceColumnsClause
    (Whitespace " ")
    (KeywordReplace "REPLACE")
    (Whitespace " ")
    (KeywordColumns "COLUMNS")
    (Whitespace " ")
    (LParen "(")
    (ColumnDefinition
      (Identifier "a")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))
    (Comma ",")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "b")
      (DataType
        (Whitespace " ")
        (KeywordString "STRING")))
    (RParen ")")))"#
  );
}
