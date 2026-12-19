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
  (TableReference
    (Whitespace " ")
    (Identifier "p"))
  (AttachPartitionClause
    (Whitespace " ")
    (KeywordAttach "ATTACH")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (TableReference
      (Whitespace " ")
      (Identifier "p_1"))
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
