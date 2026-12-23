use super::*;

#[test]
fn tsql__describe__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
