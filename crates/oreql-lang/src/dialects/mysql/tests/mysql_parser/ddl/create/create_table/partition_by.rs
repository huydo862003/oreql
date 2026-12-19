use super::*;

#[test]
fn mysql__create_table__partition_by_range__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE logs (id INT) PARTITION BY RANGE (id)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "logs"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (KeywordRange "RANGE")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))))"#
  );
}

#[test]
fn mysql__create_table__partition_by_range_columns__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE logs (id INT, created_at DATE) PARTITION BY RANGE COLUMNS (id, created_at)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "logs"))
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
    (Identifier "created_at")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (KeywordRange "RANGE")
    (Whitespace " ")
    (KeywordColumns "COLUMNS")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "created_at")
      (RParen ")"))))"#
  );
}

#[test]
fn mysql__create_table__partition_by_hash_partitions__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE items (id INT) PARTITION BY HASH (id) PARTITIONS 4",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "items"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (KeywordHash "HASH")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))
    (Whitespace " ")
    (KeywordPartitions "PARTITIONS")
    (NumberLiteral
      (Whitespace " ")
      (Number "4"))))"#
  );
}
