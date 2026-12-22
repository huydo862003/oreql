use super::*;

#[test]
fn duckdb__commands__describe__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
