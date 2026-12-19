use super::*;

/// ALTER TABLE ALTER COLUMN SET NOT NULL
#[test]
fn postgres__alter_table__alter_column_set_not_null__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ALTER COLUMN c SET NOT NULL",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnSetNotNull
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))))"#
  );
}

/// ALTER TABLE ALTER COLUMN DROP NOT NULL
#[test]
fn postgres__alter_table__alter_column_drop_not_null__should_parse() {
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
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnDropNotNull
      (Whitespace " ")
      (KeywordDrop "DROP")
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))))"#
  );
}
