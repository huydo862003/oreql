use super::*;

/// Snowflake TRUNCATE TABLE
#[test]
fn snowflake__truncate__basic__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "TRUNCATE TABLE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
