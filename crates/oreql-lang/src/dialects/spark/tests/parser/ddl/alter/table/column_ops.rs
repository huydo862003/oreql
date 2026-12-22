use super::*;

/// Spark ALTER TABLE DROP COLUMN
#[test]
fn spark__alter_table__drop_column__should_parse() {
  assert_tree!(
    SparkDialect,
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

/// Spark ALTER TABLE RENAME COLUMN old TO new
#[test]
fn spark__alter_table__rename_column__should_parse() {
  assert_tree!(
    SparkDialect,
    "ALTER TABLE t RENAME COLUMN old TO new",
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
    (Identifier "old")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new")))"#
  );
}

/// Spark ALTER TABLE t ALTER COLUMN col SET NOT NULL
#[test]
fn spark__alter_table__alter_column_set_not_null__should_parse() {
  assert_tree!(
    SparkDialect,
    "ALTER TABLE t ALTER COLUMN col SET NOT NULL",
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
    (AlterColumnSetNotNull
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))))"#
  );
}

/// Spark ALTER TABLE t ALTER COLUMN col TYPE new_type (v2 only)
#[test]
fn spark__alter_table__alter_column_type__should_parse() {
  assert_tree!(
    SparkDialect,
    "ALTER TABLE t ALTER COLUMN col TYPE STRING",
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
        (KeywordString "STRING")))))"#
  );
}

/// Spark ALTER TABLE t ALTER COLUMN col FIRST (v2 only)
#[test]
fn spark__alter_table__alter_column_first__should_parse() {
  assert_tree!(
    SparkDialect,
    "ALTER TABLE t ALTER COLUMN col FIRST",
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
    (AlterColumnPosition
      (Whitespace " ")
      (KeywordFirst "FIRST"))))"#
  );
}

/// Spark ALTER TABLE t ALTER COLUMN col DROP NOT NULL
#[test]
fn spark__alter_table__alter_column_drop_not_null__should_parse() {
  assert_tree!(
    SparkDialect,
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
