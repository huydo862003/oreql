use super::*;

#[test]
fn mysql__describe__table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DESCRIBE users",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "users"))"#
  );
}
