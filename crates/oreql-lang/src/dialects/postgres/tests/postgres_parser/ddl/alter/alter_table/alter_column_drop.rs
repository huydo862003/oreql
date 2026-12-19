use super::*;

#[test]
fn postgres__alter_table__alter_column_drop_default_and_not_null__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ALTER COLUMN c DROP DEFAULT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (ColumnReference
    (Whitespace " ")
    (Identifier "c"))
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDefault "DEFAULT"))"#
  );
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ALTER COLUMN c DROP NOT NULL",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (ColumnReference
    (Whitespace " ")
    (Identifier "c"))
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordNull "NULL"))"#
  );
}
