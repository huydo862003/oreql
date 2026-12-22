use super::*;

/// ClickHouse CREATE TABLE with MergeTree engine (no parens) and ORDER BY
#[test]
fn clickhouse__ddl__create_table__mergetree_no_parens_order_by__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (id UInt64, name String) ENGINE = MergeTree ORDER BY id",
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
      (KeywordUint64 "UInt64")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordString "String")))
  (RParen ")")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "MergeTree"))
  (SortByProperty
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (Whitespace " ")
    (Identifier "id")))"#
  );
}

/// ClickHouse CREATE TABLE with PARTITION BY before ORDER BY
#[test]
fn clickhouse__ddl__create_table__partition_by_then_order_by__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (id UInt64, dt Date) ENGINE = MergeTree PARTITION BY toYYYYMM(dt) ORDER BY id",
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
      (KeywordUint64 "UInt64")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "dt")
    (DataType
      (Whitespace " ")
      (KeywordDate "Date")))
  (RParen ")")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "MergeTree"))
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (CallExpression
      (Whitespace " ")
      (Identifier "toYYYYMM")
      (LParen "(")
      (Identifier "dt")
      (RParen ")")))
  (SortByProperty
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (Whitespace " ")
    (Identifier "id")))"#
  );
}

/// ClickHouse CREATE TABLE with MergeTree (no parens), ORDER BY and TTL
#[test]
fn clickhouse__ddl__create_table__mergetree_order_by_ttl__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (id UInt64) ENGINE = MergeTree ORDER BY id TTL dt + INTERVAL 1 MONTH",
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
      (KeywordUint64 "UInt64")))
  (RParen ")")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "MergeTree"))
  (SortByProperty
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (Whitespace " ")
    (Identifier "id"))
  (TtlClause
    (Whitespace " ")
    (KeywordTtl "TTL")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "dt")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (IntervalLiteral
        (Whitespace " ")
        (KeywordInterval "INTERVAL")
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (Whitespace " ")
        (Identifier "MONTH")))))"#
  );
}

/// ClickHouse CREATE TABLE with Distributed engine
#[test]
fn clickhouse__ddl__create_table__distributed_engine__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (id UInt64) ENGINE = Distributed(cluster, db, t, rand())",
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
      (KeywordUint64 "UInt64")))
  (RParen ")")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (CallExpression
      (Whitespace " ")
      (Identifier "Distributed")
      (LParen "(")
      (KeywordCluster "cluster")
      (Comma ",")
      (Whitespace " ")
      (Identifier "db")
      (Comma ",")
      (Whitespace " ")
      (Identifier "t")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "rand")
        (LParen "(")
        (RParen ")"))
      (RParen ")"))))"#
  );
}
