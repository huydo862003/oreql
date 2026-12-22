use super::*;

/// Databricks ALTER TABLE t ADD CONSTRAINT name CHECK (expr)
#[test]
fn databricks__alter_table__add_constraint_check__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t ADD CONSTRAINT chk CHECK (a > 0)",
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
          (Identifier "a")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")")))))"#
  );
}

/// Databricks ALTER TABLE t DROP CONSTRAINT name
#[test]
fn databricks__alter_table__drop_constraint__should_parse() {
  assert_tree!(
    DatabricksDialect,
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

/// Databricks ALTER TABLE t ADD PARTITION (dt='2024')
#[test]
fn databricks__alter_table__add_partition__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t ADD PARTITION (dt='2024')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AddPartitionClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "dt")
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'2024'")))
      (RParen ")"))))"#
  );
}

/// Databricks ALTER TABLE t DROP PARTITION (dt='2024')
#[test]
fn databricks__alter_table__drop_partition__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t DROP PARTITION (dt='2024')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (DropPartitionClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "dt")
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'2024'")))
      (RParen ")"))))"#
  );
}

/// Databricks ALTER TABLE t RENAME PARTITION (dt = '2024-01-01') TO (dt = '2024-01-02')
#[test]
fn databricks__ddl__alter_table__rename_partition__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t RENAME PARTITION (dt = '2024-01-01') TO (dt = '2024-01-02')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (RenamePartitionClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "dt")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'2024-01-01'")))
      (RParen ")"))
    (Whitespace " ")
    (KeywordTo "TO")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "dt")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'2024-01-02'")))
      (RParen ")"))))"#
  );
}

/// Databricks ALTER TABLE t PARTITION (key='val') SET LOCATION 'path'
#[test]
fn databricks__alter_table__partition__set_location__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t PARTITION (key='val') SET LOCATION 'path'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (KeywordKey "key")
      (Operator
        (Eq "="))
      (StringLiteral
        (String "'val'")))
    (RParen ")"))
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordLocation "LOCATION")
  (StringLiteral
    (Whitespace " ")
    (String "'path'")))"#
  );
}
