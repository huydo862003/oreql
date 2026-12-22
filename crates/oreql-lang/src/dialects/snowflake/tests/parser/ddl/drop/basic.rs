use super::*;

/// Snowflake DROP MATERIALIZED VIEW [IF EXISTS]
#[test]
fn snowflake__drop_materialized_view__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "DROP MATERIALIZED VIEW IF EXISTS mv",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "mv"))"#
  );
}

/// Snowflake DROP TABLE, DROP VIEW, DROP SCHEMA
#[test]
fn snowflake__drop__basic__should_parse() {
  // DROP TABLE
  assert_tree!(
    SnowflakeDialect,
    "DROP TABLE t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
  // DROP TABLE IF EXISTS
  assert_tree!(
    SnowflakeDialect,
    "DROP TABLE IF EXISTS t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t"))"#
  );
  // DROP VIEW
  assert_tree!(
    SnowflakeDialect,
    "DROP VIEW v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v"))"#
  );
  // DROP VIEW IF EXISTS
  assert_tree!(
    SnowflakeDialect,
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
  // DROP SCHEMA
  assert_tree!(
    SnowflakeDialect,
    "DROP SCHEMA s",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "s"))"#
  );
  // DROP SCHEMA IF EXISTS
  assert_tree!(
    SnowflakeDialect,
    "DROP SCHEMA IF EXISTS s",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "s"))"#
  );
}
