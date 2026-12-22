use super::*;

/// ClickHouse column CODEC constraint
#[test]
fn clickhouse__create_table__column_codec__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (id UInt32 CODEC(LZ4)) ENGINE = MergeTree() ORDER BY id",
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
      (KeywordUint32 "UInt32"))
    (CodecConstraint
      (Whitespace " ")
      (KeywordCodec "CODEC")
      (LParen "(")
      (Identifier "LZ4")
      (RParen ")")))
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
    (Identifier "id")))"#
  );
}

/// ClickHouse column MATERIALIZED constraint
#[test]
fn clickhouse__create_table__column_materialized__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (id UInt32, expr UInt32 MATERIALIZED id * 2) ENGINE = MergeTree() ORDER BY id",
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
    (Identifier "expr")
    (DataType
      (Whitespace " ")
      (KeywordUint32 "UInt32"))
    (ColumnExpressionConstraint
      (Whitespace " ")
      (KeywordMaterialized "MATERIALIZED")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "id")
        (Operator
          (Whitespace " ")
          (Star "*"))
        (NumberLiteral
          (Whitespace " ")
          (Number "2")))))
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
    (Identifier "id")))"#
  );
}

/// ClickHouse column ALIAS constraint
#[test]
fn clickhouse__create_table__column_alias__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (id UInt32, name_alias String ALIAS id) ENGINE = MergeTree() ORDER BY id",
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
    (Identifier "name_alias")
    (DataType
      (Whitespace " ")
      (KeywordString "String"))
    (ColumnExpressionConstraint
      (Whitespace " ")
      (KeywordAlias "ALIAS")
      (Whitespace " ")
      (Identifier "id")))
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
    (Identifier "id")))"#
  );
}

/// ClickHouse column EPHEMERAL constraint
#[test]
fn clickhouse__create_table__column_ephemeral__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (id UInt32, tmp UInt32 EPHEMERAL 0) ENGINE = MergeTree() ORDER BY id",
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
    (Identifier "tmp")
    (DataType
      (Whitespace " ")
      (KeywordUint32 "UInt32"))
    (ColumnExpressionConstraint
      (Whitespace " ")
      (KeywordEphemeral "EPHEMERAL")
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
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
    (Identifier "id")))"#
  );
}

/// ClickHouse column per-column TTL constraint
#[test]
fn clickhouse__create_table__column_ttl__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (id UInt32, ts DateTime TTL ts + INTERVAL 1 DAY) ENGINE = MergeTree() ORDER BY id",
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
      (KeywordDatetime "DateTime"))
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
            (Number "1"))
          (Whitespace " ")
          (Identifier "DAY")))))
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
    (Identifier "id")))"#
  );
}
