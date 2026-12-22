use super::*;

#[test]
fn duckdb__create_table__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (a INTEGER)",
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
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}

/// DuckDB CREATE TABLE IF NOT EXISTS
#[test]
fn duckdb__create_table__if_not_exists__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE IF NOT EXISTS t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

/// DuckDB CREATE TEMP TABLE
#[test]
fn duckdb__create_table__temp__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TEMP TABLE t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemp "TEMP")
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
  (RParen ")"))"#
  );
}

/// DuckDB CREATE TABLE AS SELECT WITH NO DATA - schema only
#[test]
fn duckdb__create_table__ctas_with_no_data__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t AS SELECT * FROM s WITH NO DATA",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StarExpression
          (Whitespace " ")
          (Star "*"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s"))))
  (WithDataClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordData "DATA")))"#
  );
}
