use super::*;

/// Databricks CREATE TABLE ... USING delta (lowercase) with LOCATION
#[test]
fn databricks__ddl__create_table__using_delta_lowercase_with_location__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (id INT) USING delta LOCATION '/path/to/data'",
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
  (UsingProperty
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (KeywordDelta "delta"))
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/path/to/data'"))))"#
  );
}

/// Databricks CREATE TABLE ... USING DELTA with LOCATION
#[test]
fn databricks__create_table__using_delta__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE events (id BIGINT) USING DELTA LOCATION '/data/events'",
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
      (KeywordBigint "BIGINT")))
  (RParen ")")
  (UsingProperty
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (KeywordDelta "DELTA"))
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/data/events'"))))"#
  );
}
