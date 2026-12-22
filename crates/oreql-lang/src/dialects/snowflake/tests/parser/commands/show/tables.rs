use super::*;

/// SnowflakeDialect supports SHOW TABLES to list tables
#[test]
fn snowflake__commands__show__tables__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES"))"#
  );
}
