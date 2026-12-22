use super::*;

/// MySQL ALTER TABLE ... DROP PRIMARY KEY
#[test]
fn mysql__alter_table__drop_primary_key__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t DROP PRIMARY KEY",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterDropPrimaryKeyClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")))"#
  );
}

/// MySQL ALTER TABLE column operations: DROP, MODIFY, CHANGE, RENAME
#[test]
fn mysql__alter_table__column_ops__should_parse() {
  // DROP COLUMN
  assert_tree!(
    MysqlDialect,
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
    MysqlDialect,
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
    MysqlDialect,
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

/// MySQL ALTER TABLE MODIFY COLUMN and CHANGE COLUMN
#[test]
fn mysql__alter_table__modify_change_column__should_parse() {
  // MODIFY COLUMN
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t MODIFY COLUMN col VARCHAR(100)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterModifyColumnClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "col")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "100"))
          (RParen ")"))))))"#
  );
  // CHANGE COLUMN old new type
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t CHANGE COLUMN old_col new_col INT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterChangeColumnClause
    (Whitespace " ")
    (KeywordChange "CHANGE")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "old_col")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "new_col")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))))"#
  );
}

/// MySQL ALTER TABLE DROP CHECK name
#[test]
fn mysql__alter_table__drop_check__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t DROP CHECK chk_name",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropCheckClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (Whitespace " ")
    (Identifier "chk_name")))"#
  );
}

/// MySQL ALTER TABLE ALTER CHECK name ENFORCED|NOT ENFORCED
#[test]
fn mysql__alter_table__alter_check_enforced__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ALTER CHECK chk_name ENFORCED",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterCheckClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (Whitespace " ")
    (Identifier "chk_name")
    (Whitespace " ")
    (KeywordEnforced "ENFORCED")))"#
  );
}
