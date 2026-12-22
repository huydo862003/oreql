use super::*;

/// Snowflake basic CREATE TABLE
#[test]
fn snowflake__ddl__create_table__basic__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE users (id INTEGER, name VARCHAR)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "users")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")))
  (RParen ")"))"#
  );
}

/// Snowflake CREATE TABLE CLUSTER BY: define clustering keys for automatic data organization
#[test]
fn snowflake__create_table__cluster_by__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT) CLUSTER BY (id)",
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
  (ClusterByProperty
    (Whitespace " ")
    (KeywordClusterBy "CLUSTER BY")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))))"#
  );
}

/// Snowflake CREATE TABLE DATA_RETENTION_TIME_IN_DAYS: set time travel retention period in days
#[test]
fn snowflake__create_table__data_retention_time__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT) DATA_RETENTION_TIME_IN_DAYS = 7",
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
  (DataRetentionTimeProperty
    (Whitespace " ")
    (KeywordDataRetentionTimeInDays "DATA_RETENTION_TIME_IN_DAYS")
    (Whitespace " ")
    (Eq "=")
    (NumberLiteral
      (Whitespace " ")
      (Number "7"))))"#
  );
}

/// Snowflake CREATE TABLE COMMENT: add a table description shown in Snowflake UI
#[test]
fn snowflake__create_table__comment__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT) COMMENT = 'my table'",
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
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (Whitespace " ")
    (Eq "=")
    (StringLiteral
      (Whitespace " ")
      (String "'my table'"))))"#
  );
}
