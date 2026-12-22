use super::*;

#[test]
fn mysql__commands__describe__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
