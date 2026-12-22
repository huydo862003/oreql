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
  (Whitespace " ")
  (Identifier "p1")
  (TablePartitionOfClause
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (Identifier "parent"))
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

#[test]
fn postgres__create_table__partition_of_range__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE child PARTITION OF parent FOR VALUES FROM (1) TO (100)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "child")
  (TablePartitionOfClause
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (Identifier "parent"))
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
      (RParen ")"))))"#
  );
}
