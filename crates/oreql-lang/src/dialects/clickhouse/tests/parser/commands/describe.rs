use super::*;

/// ClickHouse DESCRIBE TABLE shows table structure
#[test]
fn clickhouse__commands__describe__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
