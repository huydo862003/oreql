use super::*;

#[test]
fn hive__alter_table__add_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ALTER TABLE t ADD PARTITION (dt='2024-01-01')"#,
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
          (String "'2024-01-01'")))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__alter_table__add_partition_with_location__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ALTER TABLE t ADD PARTITION (dt='2024-01-01') LOCATION '/data/t/dt=2024-01-01'"#,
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
          (String "'2024-01-01'")))
      (RParen ")"))
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/data/t/dt=2024-01-01'"))))"#
  );
}

#[test]
fn hive__alter_table__add_partition_if_not_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ALTER TABLE t ADD IF NOT EXISTS PARTITION (dt='2024-01-01')"#,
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
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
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
