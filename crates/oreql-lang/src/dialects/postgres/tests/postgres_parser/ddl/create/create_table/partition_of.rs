use super::*;

#[test]
fn postgres__create_table__partition_of__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE p1 PARTITION OF parent FOR VALUES IN (1, 2)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "p1"))
  (TablePartitionOfClause
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (KeywordOf "OF")
    (TableReference
      (Whitespace " ")
      (Identifier "parent")))
  (PartitionBoundProperty
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (KeywordIn "IN")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (RParen ")"))))"#
  );
}
