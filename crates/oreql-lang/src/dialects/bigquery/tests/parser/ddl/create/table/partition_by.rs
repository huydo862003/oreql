use super::*;

/// BigQuery CREATE TABLE PARTITION BY with TIMESTAMP_TRUNC() expression for time-unit partitioning
#[test]
fn bigquery__create_table__partition_by__timestamp_trunc__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (id INT64, ts TIMESTAMP) PARTITION BY TIMESTAMP_TRUNC(ts, DAY)",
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
      (KeywordInt64 "INT64")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "ts")
    (DataType
      (Whitespace " ")
      (KeywordTimestamp "TIMESTAMP")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (CallExpression
      (Whitespace " ")
      (Identifier "TIMESTAMP_TRUNC")
      (LParen "(")
      (Identifier "ts")
      (Comma ",")
      (Whitespace " ")
      (Identifier "DAY")
      (RParen ")"))))"#
  );
}

/// BigQuery CREATE TABLE with PARTITION BY date column
#[test]
fn bigquery__create_table__partition_by__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE events (id INT64, event_date DATE) PARTITION BY event_date",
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
      (KeywordInt64 "INT64")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "event_date")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (Identifier "event_date")))"#
  );
}

/// BigQuery CREATE TABLE PARTITION BY RANGE_BUCKET with generated array
#[test]
fn bigquery__create_table__partition_range_bucket__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (col INT64) PARTITION BY RANGE_BUCKET(col, GENERATE_ARRAY(0, 100, 10))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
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
      (KeywordInt64 "INT64")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (CallExpression
      (Whitespace " ")
      (Identifier "RANGE_BUCKET")
      (LParen "(")
      (Identifier "col")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "GENERATE_ARRAY")
        (LParen "(")
        (NumberLiteral
          (Number "0"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "100"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "10"))
        (RParen ")"))
      (RParen ")"))))"#
  );
}
