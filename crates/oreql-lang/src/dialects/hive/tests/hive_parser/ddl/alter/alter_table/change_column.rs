use super::*;

#[test]
fn hive__alter_table__change_column__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ALTER TABLE t CHANGE COLUMN old_name new_name STRING"#,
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
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "old_name")
    (Whitespace " ")
    (Identifier "new_name")
    (DataType
      (Whitespace " ")
      (KeywordString "STRING"))))"#
  );
}

#[test]
fn hive__alter_table__change_column_no_keyword__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ALTER TABLE t CHANGE old_name new_name INT"#,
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
    (Identifier "old_name")
    (Whitespace " ")
    (Identifier "new_name")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))))"#
  );
}
