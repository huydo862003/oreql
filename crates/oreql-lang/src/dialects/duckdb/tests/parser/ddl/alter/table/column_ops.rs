use super::*;

/// DuckDB ALTER TABLE rename and drop operations
#[test]
fn duckdb__alter_table__rename_drop__should_parse() {
  // RENAME TO
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t RENAME TO new_t",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_t")))"#
  );
  // RENAME COLUMN
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t RENAME COLUMN old_col TO new_col",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableRenameColumnClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "old_col")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_col")))"#
  );
  // DROP COLUMN
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t DROP COLUMN col",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropColumnClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "col")))"#
  );
}

/// DuckDB ALTER TABLE ALTER COLUMN col TYPE new_type [USING expr]
#[test]
fn duckdb__alter_table__alter_column_type__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t ALTER COLUMN col TYPE INTEGER",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "col")
    (AlterColumnType
      (Whitespace " ")
      (KeywordType "TYPE")
      (DataType
        (Whitespace " ")
        (KeywordInteger "INTEGER")))))"#
  );
}

/// DuckDB ALTER TABLE ALTER COLUMN col SET DEFAULT expr
#[test]
fn duckdb__alter_table__alter_column_set_default__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t ALTER COLUMN col SET DEFAULT 42",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "col")
    (AlterColumnSetDefault
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "42")))))"#
  );
}

/// DuckDB ALTER TABLE ALTER COLUMN col DROP NOT NULL
#[test]
fn duckdb__alter_table__alter_column__drop_not_null__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t ALTER COLUMN col DROP NOT NULL",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "col")
    (AlterColumnDropNotNull
      (Whitespace " ")
      (KeywordDrop "DROP")
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))))"#
  );
}
