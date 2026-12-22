use super::*;

/// MySQL CREATE TABLE with PARTITION BY RANGE
#[test]
fn mysql__create_table__partition_by_range__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT) PARTITION BY RANGE (id) (PARTITION p0 VALUES LESS THAN (100), PARTITION p1 VALUES LESS THAN (200))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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
      (RParen ")"))
    (Whitespace " ")
    (LParen "(")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p0")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (Identifier "LESS")
    (Whitespace " ")
    (Identifier "THAN")
    (Whitespace " ")
    (LParen "(")
    (Number "100")
    (RParen ")")
    (Comma ",")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p1")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (Identifier "LESS")
    (Whitespace " ")
    (Identifier "THAN")
    (Whitespace " ")
    (LParen "(")
    (Number "200")
    (RParen ")")
    (RParen ")")))"#
  );
}

/// MySQL CREATE TABLE with PARTITION BY LIST
#[test]
fn mysql__create_table__partition_by_list__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT) PARTITION BY LIST (id) (PARTITION p0 VALUES IN (1, 2), PARTITION p1 VALUES IN (3, 4))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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
    (KeywordList "LIST")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))
    (Whitespace " ")
    (LParen "(")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p0")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (LParen "(")
    (Number "1")
    (Comma ",")
    (Whitespace " ")
    (Number "2")
    (RParen ")")
    (Comma ",")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p1")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (LParen "(")
    (Number "3")
    (Comma ",")
    (Whitespace " ")
    (Number "4")
    (RParen ")")
    (RParen ")")))"#
  );
}

/// MySQL CREATE TABLE with PARTITION BY KEY
#[test]
fn mysql__create_table__partition_by_key__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT) PARTITION BY KEY (id) PARTITIONS 4",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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
    (KeywordKey "KEY")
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

/// MySQL CREATE TABLE with PARTITION BY HASH
#[test]
fn mysql__create_table__partition_by_hash__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT) PARTITION BY HASH (id) PARTITIONS 4",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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

/// MySQL CREATE TABLE PARTITION BY RANGE COLUMNS (multi-column range)
#[test]
fn mysql__create_table__partition_by_range_columns__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a INT, b INT) PARTITION BY RANGE COLUMNS (a, b) (PARTITION p0 VALUES LESS THAN (10, 20))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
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
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")"))
    (Whitespace " ")
    (LParen "(")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p0")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (Identifier "LESS")
    (Whitespace " ")
    (Identifier "THAN")
    (Whitespace " ")
    (LParen "(")
    (Number "10")
    (Comma ",")
    (Whitespace " ")
    (Number "20")
    (RParen ")")
    (RParen ")")))"#
  );
}

/// MySQL CREATE TABLE PARTITION BY LINEAR HASH
#[test]
fn mysql__create_table__partition_by_linear_hash__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT) PARTITION BY LINEAR HASH (id) PARTITIONS 4",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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
    (KeywordLinear "LINEAR")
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

/// MySQL CREATE TABLE PARTITION BY LIST COLUMNS (multi-column list)
#[test]
fn mysql__create_table__partition_by_list_columns__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a INT, b INT) PARTITION BY LIST COLUMNS (a, b) (PARTITION p0 VALUES IN ((1, 1), (2, 2)))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (KeywordList "LIST")
    (Whitespace " ")
    (KeywordColumns "COLUMNS")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")"))
    (Whitespace " ")
    (LParen "(")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p0")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (LParen "(")
    (LParen "(")
    (Number "1")
    (Comma ",")
    (Whitespace " ")
    (Number "1")
    (RParen ")")
    (Comma ",")
    (Whitespace " ")
    (LParen "(")
    (Number "2")
    (Comma ",")
    (Whitespace " ")
    (Number "2")
    (RParen ")")
    (RParen ")")
    (RParen ")")))"#
  );
}
