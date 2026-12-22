use super::*;

/// ClickHouse ALTER TABLE ... ADD COLUMN
#[test]
fn clickhouse__alter_table__add_column__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t ADD COLUMN a Int32",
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
      (Identifier "a")
      (DataType
        (Whitespace " ")
        (KeywordInt32 "Int32")))))"#
  );
}

/// ClickHouse ALTER TABLE DROP COLUMN IF EXISTS
#[test]
fn clickhouse__alter_table__drop_column__if_exists__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t DROP COLUMN IF EXISTS c",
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
    (IfExistsClause
      (Whitespace " ")
      (KeywordIf "IF")
      (Whitespace " ")
      (KeywordExists "EXISTS"))
    (Whitespace " ")
    (Identifier "c")))"#
  );
}

/// ClickHouse ALTER TABLE RENAME COLUMN old TO new
#[test]
fn clickhouse__alter_table__rename_column__should_parse() {
  assert_tree!(
    ClickhouseDialect,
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

/// ClickHouse ALTER TABLE ADD CONSTRAINT CHECK
#[test]
fn clickhouse__alter_table__add_constraint__check__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t ADD CONSTRAINT chk CHECK (c > 0)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (AlterTableAddConstraintClause
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "chk")
    (CheckConstraint
      (Whitespace " ")
      (KeywordCheck "CHECK")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "c")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")")))))"#
  );
}

/// ClickHouse ALTER TABLE CLEAR COLUMN IN PARTITION
#[test]
fn clickhouse__alter_table__clear_column_in_partition__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t CLEAR COLUMN col IN PARTITION 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableClearColumnClause
    (Whitespace " ")
    (KeywordClear "CLEAR")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "col")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// ClickHouse ALTER TABLE COMMENT COLUMN
#[test]
fn clickhouse__alter_table__comment_column__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t COMMENT COLUMN col 'text'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableCommentColumnClause
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "col")
    (Whitespace " ")
    (String "'text'")))"#
  );
}

/// ClickHouse ALTER TABLE MODIFY COLUMN
#[test]
fn clickhouse__alter_table__modify_column__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t MODIFY COLUMN col UInt32 DEFAULT 0",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableModifyColumnClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "col")
      (DataType
        (Whitespace " ")
        (KeywordUint32 "UInt32"))
      (DefaultConstraint
        (Whitespace " ")
        (KeywordDefault "DEFAULT")
        (NumberLiteral
          (Whitespace " ")
          (Number "0"))))))"#
  );
}

/// ClickHouse ALTER TABLE DROP CONSTRAINT
#[test]
fn clickhouse__alter_table__drop_constraint__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t DROP CONSTRAINT chk",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropConstraintClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "chk")))"#
  );
}
