use super::*;

/// Snowflake supports DESCRIBE to show object details
#[test]
fn snowflake__commands__describe__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
