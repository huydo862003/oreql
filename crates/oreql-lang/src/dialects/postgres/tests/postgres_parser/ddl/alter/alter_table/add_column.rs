use super::*;

/// ALTER TABLE ADD COLUMN with explicit COLUMN keyword
#[test]
fn postgres__alter_table__add_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ADD COLUMN c INTEGER",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordInt "INTEGER"))))"#
  );
}

/// ALTER TABLE ALTER COLUMN SET NOT NULL (Postgres-specific, expected to fail until implemented)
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
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (ColumnReference
    (Whitespace " ")
    (Identifier "c"))
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordNull "NULL"))"#
  );
}

/// ALTER TABLE ALTER COLUMN DROP NOT NULL (Postgres-specific, expected to fail until implemented)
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

/// ALTER TABLE ALTER COLUMN SET DEFAULT (Postgres-specific, expected to fail until implemented)
#[test]
fn postgres__alter_table__alter_column_set_default__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ALTER COLUMN c SET DEFAULT 0",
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
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (NumberLiteral
    (Whitespace " ")
    (Number "0")))"#
  );
}

/// ALTER TABLE ALTER COLUMN DROP DEFAULT (Postgres-specific, expected to fail until implemented)
#[test]
fn postgres__alter_table__alter_column_drop_default__should_parse() {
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
}
