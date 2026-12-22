use super::*;

/// Snowflake TRANSIENT table (Snowflake-specific keyword)
#[test]
fn snowflake__ddl__create_table__transient__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TRANSIENT TABLE temp_data (id INTEGER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTransient "TRANSIENT")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "temp_data")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}

/// Snowflake CREATE TEMPORARY TABLE
#[test]
fn snowflake__create_table__temporary__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TEMPORARY TABLE t (a INTEGER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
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
