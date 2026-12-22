use super::*;

/// ClickHouse basic CREATE TABLE
#[test]
fn clickhouse__ddl__create_table__basic__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE events (id UInt64, name String)",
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
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordString "String")))
  (RParen ")"))"#
  );
}

/// ClickHouse REPLACE TABLE t (...) atomically replaces a table
#[test]
fn clickhouse__replace_table__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "REPLACE TABLE t (col INT) ENGINE = MergeTree() ORDER BY col",
    r#"(CreateTableStatement
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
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
    (Identifier "col")))"#
  );
}
