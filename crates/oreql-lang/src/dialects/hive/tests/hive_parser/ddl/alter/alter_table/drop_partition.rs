use super::*;

#[test]
fn hive__alter_table__drop_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ALTER TABLE t DROP PARTITION (dt='2024-01-01')"#,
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
          (String "'2024-01-01'")))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__alter_table__drop_partition_if_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ALTER TABLE t DROP IF EXISTS PARTITION (dt='2024-01-01')"#,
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
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS")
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
          (String "'2024-01-01'")))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__alter_table__drop_partition_cascade__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ALTER TABLE t DROP PARTITION (dt='2024-01-01') CASCADE"#,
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
          (String "'2024-01-01'")))
      (RParen ")"))
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
