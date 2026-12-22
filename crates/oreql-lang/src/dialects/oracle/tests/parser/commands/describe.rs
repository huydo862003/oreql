use super::*;

#[test]
fn oracle__commands__describe__should_parse() {
  assert_tree!(
    OracleDialect,
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
