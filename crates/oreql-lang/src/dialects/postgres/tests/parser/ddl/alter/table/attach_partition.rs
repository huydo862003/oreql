use super::*;

#[test]
fn postgres__alter_table__attach_partition__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE p ATTACH PARTITION p_1 FOR VALUES IN (1)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "p")
  (AttachPartitionClause
    (Whitespace " ")
    (KeywordAttach "ATTACH")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p_1")
    (PartitionBoundProperty
      (Whitespace " ")
      (KeywordFor "FOR")
      (Whitespace " ")
      (KeywordValues "VALUES")
      (Whitespace " ")
      (KeywordIn "IN")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (RParen ")")))))"#
  );
}

#[test]
fn postgres__alter_table__attach_partition_range__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ATTACH PARTITION p FOR VALUES FROM (1) TO (100)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AttachPartitionClause
    (Whitespace " ")
    (KeywordAttach "ATTACH")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p")
    (PartitionBoundProperty
      (Whitespace " ")
      (KeywordFor "FOR")
      (Whitespace " ")
      (KeywordValues "VALUES")
      (Whitespace " ")
      (KeywordFrom "FROM")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (RParen ")"))
      (Whitespace " ")
      (KeywordTo "TO")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")")))))"#
  );
}

#[test]
fn postgres__alter_table__attach_partition_hash__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ATTACH PARTITION p FOR VALUES WITH (MODULUS 4, REMAINDER 0)",
    r#"(ErrorNode
  (Whitespace " ")
  (Number "4")
  (Comma ",")
  (Whitespace " ")
  (Identifier "REMAINDER")
  (Whitespace " ")
  (Number "0")
  (RParen ")"))"#
  );
}
