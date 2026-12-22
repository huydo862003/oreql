use super::*;

/// Redshift ALTER TABLE ALTER COLUMN col TYPE new_type
#[test]
fn redshift__alter_table__alter_column_type__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER COLUMN name TYPE VARCHAR(200)",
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
    (Identifier "name")
    (AlterColumnType
      (Whitespace " ")
      (KeywordType "TYPE")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "200"))
          (RParen ")"))))))"#
  );
}

/// Redshift ALTER TABLE ALTER COLUMN col ENCODE enc
#[test]
fn redshift__alter_table__alter_column_encode__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER COLUMN id ENCODE LZO",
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
    (Identifier "id")
    (AlterColumnEncodeClause
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "LZO"))))"#
  );
}

/// Redshift ALTER TABLE ... ADD COLUMN
#[test]
fn redshift__alter_table__add_column__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ADD COLUMN col INTEGER",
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
      (Identifier "col")
      (DataType
        (Whitespace " ")
        (KeywordInteger "INTEGER")))))"#
  );
}

/// Redshift ALTER TABLE column and rename operations
#[test]
fn redshift__alter_table__drop_rename__should_parse() {
  // DROP COLUMN
  assert_tree!(
    RedshiftDialect,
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
  // RENAME COLUMN
  assert_tree!(
    RedshiftDialect,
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
  // RENAME TO
  assert_tree!(
    RedshiftDialect,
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
}
