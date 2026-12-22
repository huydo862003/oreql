use super::*;

/// BigQuery dialect-specific data types
#[test]
fn bigquery__create_table__data_types__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (a FLOAT64, b BYTES, c BOOL, d DATETIME, e GEOGRAPHY)",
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
      (KeywordFloat64 "FLOAT64")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordBytes "BYTES")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordBool "BOOL")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordDatetime "DATETIME")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordGeography "GEOGRAPHY")))
  (RParen ")"))"#
  );
}

/// BigQuery JSON and INTERVAL types
#[test]
fn bigquery__create_table__json_interval_types__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (a JSON, b INTERVAL)",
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
      (KeywordJson "JSON")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInterval "INTERVAL")))
  (RParen ")"))"#
  );
}
