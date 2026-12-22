use super::*;

/// ClickHouse `CREATE MATERIALIZED VIEW mv POPULATE AS SELECT ...`
#[test]
fn clickhouse__create_view__materialized__populate__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE MATERIALIZED VIEW mv POPULATE AS SELECT id FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv")
  (Whitespace " ")
  (KeywordPopulate "POPULATE")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// ClickHouse `CREATE MATERIALIZED VIEW mv TO target AS SELECT ...`
#[test]
fn clickhouse__create_view__materialized__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE MATERIALIZED VIEW mv TO target AS SELECT id FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "target")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// ClickHouse `CREATE MATERIALIZED VIEW mv REFRESH EVERY n HOUR AS SELECT ...` refreshable MV
#[test]
fn clickhouse__create_mv__refresh_every__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE MATERIALIZED VIEW mv REFRESH EVERY 1 HOUR AS SELECT count() FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv")
  (RefreshEveryClause
    (Whitespace " ")
    (KeywordRefresh "REFRESH")
    (Whitespace " ")
    (KeywordEvery "EVERY")
    (Whitespace " ")
    (Number "1")
    (Whitespace " ")
    (KeywordHour "HOUR"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (CallExpression
          (Whitespace " ")
          (Identifier "count")
          (LParen "(")
          (RParen ")"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
