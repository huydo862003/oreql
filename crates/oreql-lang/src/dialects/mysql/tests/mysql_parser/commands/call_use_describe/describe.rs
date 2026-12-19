use super::*;

#[test]
fn mysql__describe_table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DESCRIBE users",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (TableReference
    (Whitespace " ")
    (Identifier "users")))"#
  );
}
