use super::*;

/// ClickHouse CREATE TABLE MergeTree with ORDER BY and PARTITION BY: standard table organization clauses
#[test]
fn clickhouse__create_table__mergetree__order_by_partition_by__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE events (id UInt64, ts DateTime) ENGINE = MergeTree() ORDER BY id PARTITION BY toYYYYMM(ts)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "events")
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
    (Identifier "ts")
    (DataType
      (Whitespace " ")
      (KeywordDatetime "DateTime")))
  (RParen ")")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (CallExpression
      (Whitespace " ")
      (Identifier "MergeTree")
      (LParen "(")
      (RParen ")")))
  (SortByProperty
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (Whitespace " ")
    (Identifier "id"))
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (CallExpression
      (Whitespace " ")
      (Identifier "toYYYYMM")
      (LParen "(")
      (Identifier "ts")
      (RParen ")"))))"#
  );
}

/// ClickHouse CREATE TABLE ... ENGINE = MergeTree()
#[test]
fn clickhouse__create_table__engine__mergetree__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE events (id UInt64, ts DateTime) ENGINE = MergeTree()",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "events")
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
    (Identifier "ts")
    (DataType
      (Whitespace " ")
      (KeywordDatetime "DateTime")))
  (RParen ")")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (CallExpression
      (Whitespace " ")
      (Identifier "MergeTree")
      (LParen "(")
      (RParen ")"))))"#
  );
}

/// ClickHouse CREATE TABLE t AS src ENGINE = ... (clone from source)
#[test]
fn clickhouse__create_table__as_src__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t AS src ENGINE = MergeTree()",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "src")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (CallExpression
      (Whitespace " ")
      (Identifier "MergeTree")
      (LParen "(")
      (RParen ")"))))"#
  );
}

/// ClickHouse CREATE TABLE PRIMARY KEY clause
#[test]
fn clickhouse__create_table__primary_key__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (id UInt32) ENGINE = MergeTree() ORDER BY id PRIMARY KEY id",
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
      (KeywordUint32 "UInt32")))
  (RParen ")")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (CallExpression
      (Whitespace " ")
      (Identifier "MergeTree")
      (LParen "(")
      (RParen ")")))
  (SortByProperty
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (Whitespace " ")
    (Identifier "id"))
  (PrimaryKeyProperty
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (Identifier "id")))"#
  );
}

/// ClickHouse CREATE TABLE SAMPLE BY clause
#[test]
fn clickhouse__create_table__sample_by__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (id UInt32) ENGINE = MergeTree() ORDER BY id SAMPLE BY id",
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
      (KeywordUint32 "UInt32")))
  (RParen ")")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (CallExpression
      (Whitespace " ")
      (Identifier "MergeTree")
      (LParen "(")
      (RParen ")")))
  (SortByProperty
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (Whitespace " ")
    (Identifier "id"))
  (SampleByProperty
    (Whitespace " ")
    (KeywordSample "SAMPLE")
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (Identifier "id")))"#
  );
}

/// ClickHouse CREATE TABLE with TTL clause
#[test]
fn clickhouse__create_table__ttl__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (id UInt32, ts DateTime) ENGINE = MergeTree() ORDER BY id TTL ts + INTERVAL 7 DAY",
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
      (KeywordUint32 "UInt32")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "ts")
    (DataType
      (Whitespace " ")
      (KeywordDatetime "DateTime")))
  (RParen ")")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (CallExpression
      (Whitespace " ")
      (Identifier "MergeTree")
      (LParen "(")
      (RParen ")")))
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
      (Identifier "ts")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (IntervalLiteral
        (Whitespace " ")
        (KeywordInterval "INTERVAL")
        (NumberLiteral
          (Whitespace " ")
          (Number "7"))
        (Whitespace " ")
        (Identifier "DAY")))))"#
  );
}

/// ClickHouse CREATE TABLE with SETTINGS clause
#[test]
fn clickhouse__create_table__settings__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (id UInt32) ENGINE = MergeTree() ORDER BY id SETTINGS index_granularity = 8192",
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
      (KeywordUint32 "UInt32")))
  (RParen ")")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (CallExpression
      (Whitespace " ")
      (Identifier "MergeTree")
      (LParen "(")
      (RParen ")")))
  (SortByProperty
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (Whitespace " ")
    (Identifier "id"))
  (SettingsClause
    (Whitespace " ")
    (KeywordSettings "SETTINGS")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "index_granularity")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "8192")))))"#
  );
}
