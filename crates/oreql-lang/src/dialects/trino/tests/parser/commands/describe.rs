use super::*;

/// Trino supports DESCRIBE to show table structure
#[test]
fn trino__commands__describe__should_parse() {
  assert_tree!(
    TrinoDialect,
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
