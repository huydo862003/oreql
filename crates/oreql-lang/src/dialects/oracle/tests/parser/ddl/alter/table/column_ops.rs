use super::*;

/// Oracle ALTER TABLE ... MODIFY changes column definition
#[test]
fn oracle__alter_table__modify_column__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t MODIFY col VARCHAR2(100)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (OracleAlterModifyClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "col")
      (DataType
        (Whitespace " ")
        (KeywordVarchar2 "VARCHAR2")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "100"))
          (RParen ")"))))))"#
  );
}

/// Oracle ALTER TABLE ... DROP COLUMN col CASCADE CONSTRAINTS
#[test]
fn oracle__alter_table__drop_column_cascade__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t DROP COLUMN col CASCADE CONSTRAINTS",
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
    (Identifier "col")
    (DropBehaviorClause
      (Whitespace " ")
      (KeywordCascade "CASCADE"))
    (Whitespace " ")
    (KeywordConstraints "CONSTRAINTS")))"#
  );
}

/// Oracle ALTER TABLE ... SET UNUSED COLUMN col
#[test]
fn oracle__alter_table__set_unused_column__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t SET UNUSED COLUMN col",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (OracleSetUnusedClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (Identifier "UNUSED")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "col")))"#
  );
}

/// Oracle ALTER TABLE ... DROP UNUSED COLUMNS
#[test]
fn oracle__alter_table__drop_unused_columns__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t DROP UNUSED COLUMNS",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (OracleDropUnusedColumnsClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (Identifier "UNUSED")
    (Whitespace " ")
    (KeywordColumns "COLUMNS")))"#
  );
}

/// Oracle ALTER TABLE ... RENAME COLUMN
#[test]
fn oracle__alter_table__rename_column__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t RENAME COLUMN old_name TO new_name",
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
    (Identifier "old_name")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_name")))"#
  );
}

/// Oracle ALTER TABLE DROP (col) - Oracle-style drop with parentheses
#[test]
fn oracle__alter_table__drop_column_parens__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t DROP (col)",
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
    (LParen "(")
    (Identifier "col")
    (RParen ")")))"#
  );
}

/// Oracle ALTER TABLE MODIFY (col INVISIBLE) - hide column (INVISIBLE parsed as DataType keyword)
#[test]
fn oracle__alter_table__modify_invisible__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t MODIFY (col INVISIBLE)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (OracleAlterModifyClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (LParen "(")
    (ColumnDefinition
      (Identifier "col")
      (DataType
        (Whitespace " ")
        (KeywordInvisible "INVISIBLE")))
    (RParen ")")))"#
  );
}
