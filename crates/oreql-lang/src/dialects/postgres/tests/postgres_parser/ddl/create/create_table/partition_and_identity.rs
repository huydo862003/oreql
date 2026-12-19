use super::*;

#[test]
fn postgres__create_table__partition_by_range__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE p (id INT, dt DATE) PARTITION BY RANGE (dt)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "p"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "dt")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (CallExpression
      (Whitespace " ")
      (KeywordRange "RANGE")
      (Whitespace " ")
      (LParen "(")
      (Identifier "dt")
      (RParen ")"))))"#
  );
}

#[test]
fn postgres__create_table__partition_of_for_values__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE p_2026 PARTITION OF p FOR VALUES FROM ('2026-01-01') TO ('2027-01-01')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "p_2026"))
  (TablePartitionOfClause
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (KeywordOf "OF")
    (TableReference
      (Whitespace " ")
      (Identifier "p")))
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
      (StringLiteral
        (String "'2026-01-01'"))
      (RParen ")"))
    (Whitespace " ")
    (KeywordTo "TO")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (StringLiteral
        (String "'2027-01-01'"))
      (RParen ")"))))"#
  );
}

#[test]
fn postgres__create_table__generated_always_as_identity__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (id INT GENERATED ALWAYS AS IDENTITY PRIMARY KEY)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedIdentityConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (KeywordIdentity "IDENTITY"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")"))"#
  );
}
