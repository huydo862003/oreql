use super::*;

/// ClickHouse CREATE FUNCTION f AS (params) -> expr (lambda UDF)
#[test]
fn clickhouse__create_function__lambda__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE FUNCTION f AS (x) -> x + 1",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordAs "AS")
  (LambdaExpression
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "x")
      (RParen ")"))
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// ClickHouse DROP VIEW IF EXISTS
#[test]
fn clickhouse__drop_view__if_exists__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "DROP VIEW IF EXISTS v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "v"))"#
  );
}

/// ClickHouse DROP FUNCTION IF EXISTS
#[test]
fn clickhouse__drop_function__if_exists__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "DROP FUNCTION IF EXISTS f",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "f"))"#
  );
}

/// ClickHouse CREATE VIEW v AS SELECT (basic form without IF NOT EXISTS)
#[test]
fn clickhouse__ddl__create_view__basic__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE VIEW v AS SELECT id FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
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

/// ClickHouse `CREATE MATERIALIZED VIEW mv ENGINE = MergeTree ORDER BY id AS SELECT ...`
#[test]
fn clickhouse__ddl__create_materialized_view__engine_order_by__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE MATERIALIZED VIEW mv ENGINE = MergeTree ORDER BY id AS SELECT id FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv")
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

/// ClickHouse CREATE VIEW IF NOT EXISTS
#[test]
fn clickhouse__create_view__if_not_exists__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE VIEW IF NOT EXISTS v AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
